use std::fs;

fn main() {
    let path = "supplier-management/src/redis_pubs.rs";
    let mut content = fs::read_to_string(path).unwrap();
    let old = "        let fields = vec![\n            (\"event_id\", event_id.as_str()),\n            (\"event_type\", event_type),\n            (\"payload\", &serde_json::to_string(&message).map_err(|e| format!(\"Failed to serialize: {}\", e))?),\n            (\"timestamp\", &timestamp.to_string()),\n        ];";
    
    let new = "        let payload_str = serde_json::to_string(&message).map_err(|e| format!(\"Failed to serialize: {}\", e))?;\n        let ts_str = timestamp.to_string();\n        let fields = vec![\n            (\"event_id\", event_id.as_str()),\n            (\"event_type\", event_type),\n            (\"payload\", payload_str.as_str()),\n            (\"timestamp\", ts_str.as_str()),\n        ];";
    
    // Windows newlines fallback
    let old_windows = old.replace("\n", "\r\n");
    let new_windows = new.replace("\n", "\r\n");
    
    if content.contains(old) {
        content = content.replace(old, new);
    } else if content.contains(&old_windows) {
        content = content.replace(&old_windows, &new_windows);
    } else {
        println!("Could not find the block to replace.");
    }
    
    fs::write(path, content).unwrap();
}
