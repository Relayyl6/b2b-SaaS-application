import time
import base64
import json
import hmac
import hashlib

def generate_jwt(secret, payload):
    header = {"alg": "HS256", "typ": "JWT"}
    
    b64_header = base64.urlsafe_b64encode(json.dumps(header, separators=(",",":")).encode()).decode().rstrip("=")
    b64_payload = base64.urlsafe_b64encode(json.dumps(payload, separators=(",",":")).encode()).decode().rstrip("=")
    
    signature = hmac.new(secret.encode(), f"{b64_header}.{b64_payload}".encode(), hashlib.sha256).digest()
    b64_signature = base64.urlsafe_b64encode(signature).decode().rstrip("=")
    
    return f"{b64_header}.{b64_payload}.{b64_signature}"

claims = {
    "sub": "22222222-2222-2222-2222-222222222222",
    "role": "super_admin",
    "exp": int(time.time()) + 3600,
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "tier": "enterprise"
}

jwt_token = generate_jwt("something", claims)
print(f"export JWT_TOKEN={jwt_token}")
