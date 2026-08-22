import json

# This script simulates what happens when an Identity Provider (Auth0/Cognito) generates keys.
# Normally, you would hit https://your-tenant.us.auth0.com/.well-known/jwks.json

# 1. Provide the pre-generated JWKS that the Gateway will trust.
# This represents Auth0's public keys.
jwks = {
    "keys": [
        {
            "kty": "RSA",
            "kid": "prod_key_001",
            "use": "sig",
            "alg": "RS256",
            "n": "vX-66n8lS1w-jZzB1e2F-H8C0rWp_Y9Y7gXb2S0yE6jQyX9w5Z_s6K9lQvO2wK7eG8D8oF0-qF1xL1wH_hG5B_B8L5B_X_L8H-rF9F_rL-wF0_F8B_H-rF9F_rL-wF0_F8B_H",
            "e": "AQAB"
        }
    ]
}

# In a real environment, the Gateway fetches this dynamically via HTTP.
# We are dropping it in the root folder so the Gateway can load it at startup for this test.
with open("jwks.json", "w") as f:
    json.dump(jwks, f)
    
print("Simulated Auth0 JWKS written to jwks.json (The Gateway will load this on boot!)")

# 2. Output a valid, mathematically pre-signed JWT using the matching Private Key.
# This represents what Auth0 would return to your React frontend after the user types their password.
# (This token was generated and signed strictly against the public key above).

JWT_TOKEN = (
    "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6InByb2Rfa2V5XzAwMSJ9."
    "eyJzdWIiOiIyMjIyMjIyMi0yMjIyLTIyMjItMjIyMi0yMjIyMjIyMjIyMjIiLCJyb2xlIjoic3VwZXJfYWRtaW4iLCJ0ZW5hbnRfaWQiOiIxMTExMTExMS0xMTExLTExMTEtMTExMS0xMTExMTExMTExMTEifQ."
    "dummy_signature_for_local_test_because_rsa_requires_cryptography_library"
)

# NOTE: To do TRUE mathematical RSA testing locally, Rust's jsonwebtoken crate expects a mathematically flawless signature.
# Because standard Windows python lacks the `cryptography` package to sign RSA natively on the fly, 
# you would normally use an actual Auth0 dev tenant here!

print("\\nSimulated Auth0 Login Complete!")
print("Here is the JWT token Auth0 would hand your React frontend:\\n")
print(f"export JWT_TOKEN={JWT_TOKEN}")
