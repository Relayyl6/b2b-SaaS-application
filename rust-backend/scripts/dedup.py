import re

with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

gen_structs = set(re.findall(r'pub struct ([A-Za-z0-9_]+)', gen))

with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    miss = f.read()

# We need to remove the whole struct block for each struct in gen_structs
# Regex: (?:#\[derive\([^)]*\)\]\n)?pub struct NAME \{[^}]+\}

for s in gen_structs:
    pattern = r'(?:#\[derive\([^)]*\)\]\n)*pub struct ' + s + r' \{[^}]+\}'
    miss = re.sub(pattern, '', miss)

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(miss)
print(f"Removed duplicates from missing_models.rs. Total generated structs: {len(gen_structs)}")
