use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::IpAddr;
use std::str::FromStr;
use chrono::{DateTime, Utc, NaiveDate, NaiveTime};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CustomFieldSchema {
    pub entity_type: String,
    pub field_name: String,
    pub field_type: String, 
    pub is_required: bool,
}

#[derive(Debug)]
pub enum ValidationError {
    MissingRequiredField(String),
    InvalidType { field: String, expected: String, got: String },
    InvalidFormat { field: String, expected_format: String },
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::MissingRequiredField(field) => {
                write!(f, "Missing required custom field: {}", field)
            }
            ValidationError::InvalidType { field, expected, got } => {
                write!(f, "Invalid type for field '{}'. Expected {}, got {}", field, expected, got)
            }
            ValidationError::InvalidFormat { field, expected_format } => {
                write!(f, "Invalid format for field '{}'. Expected a valid {}", field, expected_format)
            }
        }
    }
}

/// Advanced validation logic acting as a schema registry parser for flexible JSONB fields.
/// Supports a comprehensive list of Supabase/PostgreSQL-like data types.
pub fn validate_metadata(payload: &Value, schema: &[CustomFieldSchema]) -> Result<(), ValidationError> {
    let empty_map = serde_json::Map::new();
    let obj = payload.as_object().unwrap_or(&empty_map);

    for field_schema in schema {
        let field_name = &field_schema.field_name;
        let value_opt = obj.get(field_name);

        match value_opt {
            Some(Value::Null) | None => {
                if field_schema.is_required {
                    return Err(ValidationError::MissingRequiredField(field_name.clone()));
                }
            }
            Some(value) => {
                // Determine actual type of the JSON value for error reporting
                let got_type = match value {
                    Value::String(_) => "string",
                    Value::Number(n) if n.is_f64() => "float",
                    Value::Number(_) => "integer",
                    Value::Bool(_) => "boolean",
                    Value::Array(_) => "array",
                    Value::Object(_) => "object",
                    Value::Null => "null",
                }.to_string();

                let expected_type = field_schema.field_type.to_lowercase();
                
                // 1. Validate Base JSON Types
                let is_valid_base_type = match expected_type.as_str() {
                    // Strings
                    "string" | "text" | "varchar" | "char" | "uuid" | "email" | "url" | "phone" | "color" | 
                    "datetime" | "timestamp" | "timestamptz" | "date" | "time" | "ip" | "ipv4" | "ipv6" | "macaddr" => value.is_string(),
                    
                    // Numbers
                    "integer" | "int" | "bigint" | "smallint" => value.is_i64() || value.is_u64(),
                    "number" | "float" | "double" | "numeric" | "decimal" | "real" => value.is_number(),
                    
                    // Booleans
                    "boolean" | "bool" => value.is_boolean(),
                    
                    // Complex
                    "array" | "list" => value.is_array(),
                    "json" | "jsonb" | "object" => value.is_object(),
                    
                    _ => true, // Unknown types pass base type check, might fail formatting
                };

                if !is_valid_base_type {
                    return Err(ValidationError::InvalidType {
                        field: field_name.clone(),
                        expected: expected_type.clone(),
                        got: got_type,
                    });
                }

                // 2. Validate String Formats (If it's a string and requires specific formatting)
                if let Some(s) = value.as_str() {
                    let format_valid = match expected_type.as_str() {
                        "uuid" => Uuid::parse_str(s).is_ok(),
                        "email" => s.contains('@') && s.contains('.'), // Basic email check
                        "url" => s.starts_with("http://") || s.starts_with("https://"), // Basic URL check
                        "ip" | "ipv4" | "ipv6" => IpAddr::from_str(s).is_ok(),
                        "macaddr" => s.len() == 17 && s.split(':').count() == 6, // Basic MAC check e.g., 00:1B:44:11:3A:B7
                        "datetime" | "timestamp" | "timestamptz" => s.parse::<DateTime<Utc>>().is_ok(),
                        "date" => NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok(),
                        "time" => NaiveTime::parse_from_str(s, "%H:%M:%S").is_ok() || NaiveTime::parse_from_str(s, "%H:%M").is_ok(),
                        "color" | "hex_color" => s.starts_with('#') && (s.len() == 4 || s.len() == 7),
                        "phone" => s.chars().all(|c| c.is_digit(10) || c == '+' || c == '-' || c == ' ' || c == '(' || c == ')'),
                        _ => true, // No specific format required
                    };

                    if !format_valid {
                        return Err(ValidationError::InvalidFormat {
                            field: field_name.clone(),
                            expected_format: expected_type.clone(),
                        });
                    }
                }
            }
        }
    }

    Ok(())
}
