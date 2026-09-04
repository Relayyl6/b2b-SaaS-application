const fs = require('fs');
const path = require('path');

const BACKEND_DIR = path.join(__dirname, '..', 'rust-backend');

function findBlueprintFiles(dir, fileList = []) {
  const files = fs.readdirSync(dir);
  for (const file of files) {
    if (file === 'target' || file === '.git' || file === 'node_modules') continue;
    const stat = fs.statSync(path.join(dir, file));
    if (stat.isDirectory()) {
      findBlueprintFiles(path.join(dir, file), fileList);
    } else if (file === 'blueprint_models.rs') {
      fileList.push(path.join(dir, file));
    }
  }
  return fileList;
}

function parseBlueprints(files) {
  const endpoints = [];
  
  for (const file of files) {
    const content = fs.readFileSync(file, 'utf8');
    const payloads = content.split('// --- Blueprint API Payload ---');
    
    let currentEndpoint = null;
    
    for (const chunk of payloads) {
      if (!chunk.trim()) continue;
      
      const apiMatch = chunk.match(/\/\/ (GET|POST|PUT|DELETE|PATCH) (\S+)/);
      if (apiMatch) {
        currentEndpoint = {
          file: file,
          method: apiMatch[1],
          path: apiMatch[2],
          reqJson: null,
          resJson: null,
          tsMethod: null
        };
        
        const reqSplit = chunk.split('//   // Request');
        if (reqSplit.length > 1) {
          const reqStr = reqSplit[1].split('//   // Response')[0];
          currentEndpoint.reqJson = extractJson(reqStr);
        }
        
        const resSplit = chunk.split('//   // Response');
        if (resSplit.length > 1) {
          const resStr = resSplit[1].split('// --- End Payload ---')[0];
          currentEndpoint.resJson = extractJson(resStr);
        }
        continue;
      }
      
      if (chunk.includes('// TypeScript SDK') && currentEndpoint) {
        const tsMatch = chunk.match(/client\.([a-zA-Z0-9_]+)\.([a-zA-Z0-9_]+)\((.*)\)/);
        if (tsMatch) {
          currentEndpoint.namespace = tsMatch[1];
          currentEndpoint.methodName = tsMatch[2];
          endpoints.push(currentEndpoint);
          currentEndpoint = null;
        }
      }
    }
  }
  return endpoints;
}

function extractJson(str) {
  try {
    let clean = str.replace(/^\/\/ /gm, '').replace(/\n\/\/ /g, '\n');
    const match = clean.match(/\{[\s\S]*\}/);
    if (match) {
      let jsonStr = match[0].replace(/,\s*}/g, '}').replace(/,\s*\]/g, ']');
      return JSON.parse(jsonStr);
    }
  } catch (e) {
    return null;
  }
  return null;
}

function generateRustTypes(obj, typeName, structs = []) {
  if (obj === null || obj === undefined) return 'serde_json::Value';
  if (Array.isArray(obj)) {
    return obj.length > 0 ? `Vec<${generateRustTypes(obj[0], typeName + "Item", structs)}>` : 'Vec<serde_json::Value>';
  }
  if (typeof obj !== 'object') {
    if (typeof obj === 'string') return 'String';
    if (typeof obj === 'number') return obj % 1 === 0 ? 'i32' : 'f64';
    if (typeof obj === 'boolean') return 'bool';
    return 'serde_json::Value';
  }
  
  let structDef = `#[derive(Serialize, Deserialize, Debug, Clone)]\n`;
  structDef += `pub struct ${typeName} {\n`;
  for (const [k, v] of Object.entries(obj)) {
    // Basic snake_case conversion for rust fields if it has camelCase or dashes
    let fieldName = k.replace(/-/g, '_').replace(/([a-z])([A-Z])/g, '$1_$2').toLowerCase();
    
    // reserved words
    if (fieldName === 'type') fieldName = 'r#type';
    
    if (fieldName !== k) {
      structDef += `    #[serde(rename = "${k}")]\n`;
    }
    
    let fieldType = 'serde_json::Value';
    
    if (v === null) {
      fieldType = 'Option<serde_json::Value>';
    } else if (Array.isArray(v)) {
      const itemName = capitalize(k.replace(/-/g, '_').replace(/s$/, '')) + "Item";
      fieldType = `Vec<${generateRustTypes(v[0], typeName + itemName, structs)}>`;
    } else if (typeof v === 'object') {
      const subTypeName = typeName + capitalize(k.replace(/-/g, '_'));
      fieldType = generateRustTypes(v, subTypeName, structs);
    } else {
      if (typeof v === 'string') fieldType = 'String';
      if (typeof v === 'number') fieldType = v % 1 === 0 ? 'i32' : 'f64';
      if (typeof v === 'boolean') fieldType = 'bool';
    }
    
    structDef += `    pub ${fieldName}: ${fieldType},\n`;
  }
  structDef += `}\n`;
  structs.push(structDef);
  return typeName;
}

function capitalize(s) {
  if (!s) return s;
  return s.charAt(0).toUpperCase() + s.slice(1);
}

function scaffoldRust() {
  const files = findBlueprintFiles(BACKEND_DIR);
  const endpoints = parseBlueprints(files);
  
  // Group by service (crate)
  const services = {};
  for (const ep of endpoints) {
    const crateMatch = ep.file.match(/rust-backend[\\\/]([^\\\/]+)[\\\/]src/);
    if (crateMatch) {
      const crateName = crateMatch[1];
      if (!services[crateName]) services[crateName] = [];
      services[crateName].push(ep);
    }
  }

  let totalRoutes = 0;
  for (const [crate, eps] of Object.entries(services)) {
    const crateDir = path.join(BACKEND_DIR, crate, 'src');
    
    const seenMethods = new Set();
    const uniqueEps = [];
    for (const ep of eps) {
      const uniqueKey = ep.namespace + '.' + ep.methodName;
      if (!seenMethods.has(uniqueKey)) {
        seenMethods.add(uniqueKey);
        uniqueEps.push(ep);
      }
    }
    
    totalRoutes += uniqueEps.length;

    let modelsContent = `use serde::{Serialize, Deserialize};\n\n`;
    let routesContent = `use actix_web::{web, HttpResponse, Responder};\nuse crate::generated_models::*;\n\n`;
    let setupContent = `pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {\n`;
    
    for (const ep of uniqueEps) {
      const reqName = capitalize(ep.namespace) + capitalize(ep.methodName) + "Request";
      const resName = capitalize(ep.namespace) + capitalize(ep.methodName) + "Response";
      
      const structs = [];
      generateRustTypes(ep.reqJson, reqName, structs);
      generateRustTypes(ep.resJson, resName, structs);
      
      modelsContent += structs.join('\n') + '\n';
      
      // Rust snake_case function name
      const fnName = (ep.namespace + "_" + ep.methodName).replace(/([A-Z])/g, "_$1").toLowerCase();
      
      // We pass the actual mocked JSON as the string so it compiles easily
      const mockResStr = ep.resJson ? JSON.stringify(ep.resJson) : "{}";
      
      routesContent += `pub async fn ${fnName}(_req: web::Json<${reqName}>) -> impl Responder {\n`;
      routesContent += `    // TODO: Implement actual business logic\n`;
      routesContent += `    let res: ${resName} = serde_json::from_str(r#"${mockResStr}"#).unwrap();\n`;
      routesContent += `    HttpResponse::Ok().json(res)\n`;
      routesContent += `}\n\n`;
      
      const method = ep.method.toLowerCase();
      setupContent += `    cfg.route("${ep.path}", web::${method}().to(${fnName}));\n`;
    }
    setupContent += `}\n`;
    
    fs.writeFileSync(path.join(crateDir, 'generated_models.rs'), modelsContent);
    fs.writeFileSync(path.join(crateDir, 'generated_routes.rs'), routesContent + setupContent);
    
    console.log(`Generated Rust boilerplate for ${crate}: ${uniqueEps.length} routes.`);
  }
}

scaffoldRust();
