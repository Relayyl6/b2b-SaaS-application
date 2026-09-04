import json
import urllib.request

req = urllib.request.Request('https://crates.io/api/v1/crates/apalis-sql')
req.add_header('User-Agent', 'MyCustomApp/1.0')
with urllib.request.urlopen(req) as f:
    data = json.loads(f.read().decode('utf-8'))
    for v in data['versions']:
        print(v['num'])
