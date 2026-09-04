import re

# Fix lib.rs
with open('analytics/src/lib.rs', 'r', encoding='utf-8') as f:
    lib = f.read()

for mod in ['cache', 'generated_models', 'generated_routes', 'events_pipeline']:
    if f'pub mod {mod};' not in lib:
        lib += f'\npub mod {mod};\n'

with open('analytics/src/lib.rs', 'w', encoding='utf-8') as f:
    f.write(lib)

# Fix reporting.rs
with open('analytics/src/reporting.rs', 'r', encoding='utf-8') as f:
    rep = f.read()

if 'use std::str::FromStr;' not in rep:
    rep = "use std::str::FromStr;\n" + rep
    with open('analytics/src/reporting.rs', 'w', encoding='utf-8') as f:
        f.write(rep)

print("Fixed lib.rs and reporting.rs")
