import os
import subprocess

def run_migrations(directory):
    if not os.path.exists(directory):
        return
        
    sql_files = sorted([f for f in os.listdir(directory) if f.endswith('.sql')])
    for sql_file in sql_files:
        path = os.path.join(directory, sql_file)
        print(f"Running migration: {path}")
        with open(path, 'rb') as f:
            sql_bytes = f.read()
            
        result = subprocess.run(
            ["wsl", "docker", "exec", "-i", "caas_postgres", "psql", "-U", "commerce_user", "-d", "commerce_shared"],
            input=sql_bytes
        )
        if result.returncode != 0:
            print(f"Error running {path}")

# We'll run the tenant-management migrations to create tenants and api_keys tables
print("Starting tenant-management migrations...")
run_migrations("tenant-management/migrations")
print("Migrations complete!")
