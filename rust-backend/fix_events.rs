use std::fs;

fn main() {
    let path = "inventory-management/src/redis_sub/events.rs";
    let mut content = fs::read_to_string(path).unwrap();
    
    // Add missing fields to CreateInventoryRequest
    content = content.replace(
        "quantity: event.quantity.unwrap_or(0),",
        "quantity: event.quantity.unwrap_or(0),\n        is_dropship: false,\n        sync_strategy: \"real-time\".to_string(),"
    );
    
    fs::write(path, content).unwrap();
}
