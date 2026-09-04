import os

def fix_vars(path):
    with open(path, 'r') as f:
        content = f.read()
    
    content = content.replace('let _start_time', 'let start_time')
    content = content.replace('let _avg_order_value', 'let avg_order_value')
    content = content.replace('let _table_name', 'let table_name')
    content = content.replace('let _status', 'let status')
    content = content.replace('let _time_window', 'let time_window')
    
    with open(path, 'w') as f:
        f.write(content)

fix_vars('analytics/src/handlers/mod.rs')
print('Fixed variables')
