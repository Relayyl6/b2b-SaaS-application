use std::fs;

fn main() {
    let path = "inventory-management/src/redis_sub/events.rs";
    let mut content = fs::read_to_string(path).unwrap();
    
    let old_query = r#"    let (qty, reserved) = sqlx::query_as::<_, (i32, i32)>(
        r#"
            SELECT quantity, reserved
            FROM inventory
            WHERE product_id = $1 FOR UPDATE
        "#,
    )"#;
    
    let new_query = r#"    let (qty, reserved, is_dropship, sync_strategy) = sqlx::query_as::<_, (i32, i32, bool, String)>(
        r#"
            SELECT quantity, reserved, is_dropship, sync_strategy
            FROM inventory
            WHERE product_id = $1 FOR UPDATE
        "#,
    )"#;

    let old_check = r#"    let available = qty - reserved;

    if available < qty_requested {"#;
    
    let new_check = r#"    let available = qty - reserved;

    if !is_dropship && available < qty_requested {"#;
    
    let old_windows = old_query.replace("\n", "\r\n");
    let new_windows = new_query.replace("\n", "\r\n");
    if content.contains(old_query) {
        content = content.replace(old_query, new_query);
    } else if content.contains(&old_windows) {
        content = content.replace(&old_windows, &new_windows);
    } else {
        println!("Could not find old_query block");
    }
    
    let old_check_win = old_check.replace("\n", "\r\n");
    let new_check_win = new_check.replace("\n", "\r\n");
    if content.contains(old_check) {
        content = content.replace(old_check, new_check);
    } else if content.contains(&old_check_win) {
        content = content.replace(&old_check_win, &new_check_win);
    } else {
        println!("Could not find old_check block");
    }
    
    fs::write(path, content).unwrap();
}
