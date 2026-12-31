const fs = require('fs');

let openapiStr = fs.readFileSync('openapi.json', 'utf8');

// First replace the Rust nested paths with flat names
openapiStr = openapiStr.replace(/"\":\s*"#\/components\/schemas\/[a-zA-Z0-9_.]+\.([^"]+)"/g, '"$ref": "#/components/schemas/$1"');

const obj = JSON.parse(openapiStr);

// Recursively delete broken refs
function fixBrokenRefs(node) {
    if (Array.isArray(node)) {
        node.forEach(fixBrokenRefs);
    } else if (node && typeof node === 'object') {
        if (node['$ref']) {
            const refPath = node['$ref'];
            if (refPath.startsWith('#/components/schemas/')) {
                const schemaName = refPath.replace('#/components/schemas/', '');
                if (!obj.components.schemas[schemaName]) {
                    console.log(Fixing broken ref: );
                    delete node['$ref'];
                    node.type = 'object';
                    node.additionalProperties = true;
                }
            }
        }
        for (const key in node) {
            fixBrokenRefs(node[key]);
        }
    }
}

fixBrokenRefs(obj);

fs.writeFileSync('openapi.json', JSON.stringify(obj, null, 2));
