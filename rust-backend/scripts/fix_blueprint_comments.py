import os
import re

base_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend"
crates = [
    "analytics", "inventory-management", "logistics", "notifications",
    "order-service", "payments", "product-catalog", "supplier-management",
    "user-management", "tenant-management", "platform"
]

for crate in crates:
    bp_file = os.path.join(base_path, crate, "src", "blueprint_models.rs")
    if not os.path.exists(bp_file):
        continue

    with open(bp_file, "r", encoding="utf-8") as f:
        content = f.read()

    # Replace /* ... */ comment wrappers with // line comments
    # Pattern: /* Blueprint API Payload N:\n<content>\n*/
    def replace_block_comment(m):
        inner = m.group(1)
        # Convert inner content to line comments
        lines = inner.split("\n")
        commented = "\n".join(f"// {line}" if not line.startswith("//") else line for line in lines)
        return f"// --- Blueprint API Payload ---\n{commented}\n// --- End Payload ---"

    new_content = re.sub(
        r'/\* Blueprint API Payload \d+:\n(.*?)\n\*/',
        replace_block_comment,
        content,
        flags=re.DOTALL
    )

    with open(bp_file, "w", encoding="utf-8") as f:
        f.write(new_content)

    print(f"Fixed {crate}/src/blueprint_models.rs")

print("All blueprint_models.rs files fixed.")
