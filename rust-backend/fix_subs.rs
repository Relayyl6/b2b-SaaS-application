use std::fs;

fn main() {
    let path = "supplier-management/src/redis_subs.rs";
    let mut content = fs::read_to_string(path).unwrap();
    
    let old = "        if let Some(secret) = &config.secret_key {";
    let new = "        if !config.hmac_secret.is_empty() {";
    
    let old_2 = "            if let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) {";
    let new_2 = "            if let Ok(mut mac) = HmacSha256::new_from_slice(config.hmac_secret.as_bytes()) {";
    
    content = content.replace(old, new);
    content = content.replace(old_2, new_2);
    
    fs::write(path, content).unwrap();
}
