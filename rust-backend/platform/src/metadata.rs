use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CustomFieldSchema {
    pub entity_type: String,
    pub field_name: String,
    pub field_type: String, // "string", "integer", "number", "boolean"
    pub is_required: bool,
}

#[derive(Debug)]
pub enum ValidationError {
    MissingRequiredField(String),
    InvalidType { field: String, expected: String, got: String },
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
        }
    }
}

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
                let is_valid_type = match field_schema.field_type.as_str() {
                    "string" => value.is_string(),
                    "integer" => value.is_i64() || value.is_u64(),
                    "number" => value.is_number(),
                    "boolean" => value.is_boolean(),
                    _ => true,
                };

                if !is_valid_type {
                    return Err(ValidationError::InvalidType {
                        field: field_name.clone(),
                        expected: field_schema.field_type.clone(),
                        got: match value {
                            Value::String(_) => "string".to_string(),
                            Value::Number(_) => "number".to_string(),
                            Value::Bool(_) => "boolean".to_string(),
                            Value::Array(_) => "array".to_string(),
                            Value::Object(_) => "object".to_string(),
                            Value::Null => "null".to_string(),
                        },
                    });
                }
            }
        }
    }

    Ok(())
}
