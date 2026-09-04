with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod_rs = f.read()

# Replace:
# let _task_id = storage
#     .schedule(job, scheduled_at.timestamp()).await.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
# With:
# let mut storage_clone = storage.get_ref().clone();
# let _task_id = storage_clone
#     .schedule(job, scheduled_at.timestamp()).await.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;

mod_rs = mod_rs.replace('let _task_id = storage\n        .schedule(', 'let mut storage_clone = storage.get_ref().clone();\n    let _task_id = storage_clone\n        .schedule(')

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod_rs)
print("Fixed storage clone")
