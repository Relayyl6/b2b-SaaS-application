import os

base_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend"
crates = [
    "analytics", "inventory-management", "logistics", "notifications",
    "order-service", "payments", "product-catalog", "supplier-management",
    "user-management", "tenant-management"
]

for folder in crates:
    src_dir = os.path.join(base_path, folder, "src")
    if not os.path.exists(src_dir):
        continue
        
    modules = []
    # Find all .rs files and subdirectories
    for item in os.listdir(src_dir):
        if item.endswith(".rs") and item not in ["main.rs", "lib.rs"]:
            modules.append(item[:-3])
        elif os.path.isdir(os.path.join(src_dir, item)) and item != "tests":
            modules.append(item)
            
    modules = sorted(list(set(modules)))
    
    lib_path = os.path.join(src_dir, "lib.rs")
    with open(lib_path, "w", encoding="utf-8") as f:
        f.write("// Auto-generated lib.rs\n\n")
        for mod in modules:
            f.write(f"pub mod {mod};\n")

print("Fixed all lib.rs files to export ALL internal modules.")
