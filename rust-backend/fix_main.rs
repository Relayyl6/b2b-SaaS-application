use std::fs;

fn main() {
    let path = "supplier-management/src/main.rs";
    let mut content = fs::read_to_string(path).unwrap();
    
    let bad_tracing = r#"    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .json()
        .init();"#;
        
    let good_tracing = r#"    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();"#;
        
    content = content.replace(bad_tracing, good_tracing);
    content = content.replace(&bad_tracing.replace("\n", "\r\n"), &good_tracing.replace("\n", "\r\n"));
    
    fs::write(path, content).unwrap();
}
