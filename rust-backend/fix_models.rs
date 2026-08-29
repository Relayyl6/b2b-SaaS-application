use std::fs;

fn main() {
    let path = "inventory-management/src/models.rs";
    let mut content = fs::read_to_string(path).unwrap();
    
    // Fix the literal `n that got injected
    content = content.replace("`n", "\n");
    content = content.replace("`r", "\r");
    
    fs::write(path, content).unwrap();
}
