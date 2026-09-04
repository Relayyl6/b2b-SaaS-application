const fs = require('fs');
const path = require('path');

const BACKEND_DIR = path.join(__dirname, '..', 'rust-backend');
const SDK_DIR = path.join(__dirname, '..', 'sdk');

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

function generateSDK(endpoints) {
  if (!fs.existsSync(SDK_DIR)) fs.mkdirSync(SDK_DIR, { recursive: true });
  if (!fs.existsSync(path.join(SDK_DIR, 'src'))) fs.mkdirSync(path.join(SDK_DIR, 'src'), { recursive: true });

  const namespaces = {};
  const seenMethods = new Set();
  
  for (const ep of endpoints) {
    if (!namespaces[ep.namespace]) namespaces[ep.namespace] = [];
    const uniqueKey = ep.namespace + '.' + ep.methodName;
    if (!seenMethods.has(uniqueKey)) {
      seenMethods.add(uniqueKey);
      namespaces[ep.namespace].push(ep);
    }
  }

  let typesContent = "// Auto-generated types\n\n";
  let clientContent = "import { FabricApiClient } from './api';\nimport * as types from './types';\n\n";
  
  for (const [ns, eps] of Object.entries(namespaces)) {
    clientContent += "export class " + capitalize(ns) + "Client {\n  constructor(private client: FabricApiClient) {}\n\n";
    
    for (const ep of eps) {
      // Prefix with namespace to avoid collisions
      const reqTypeName = capitalize(ns) + capitalize(ep.methodName) + "Request";
      const resTypeName = capitalize(ns) + capitalize(ep.methodName) + "Response";
      
      typesContent += "export interface " + reqTypeName + " " + generateType(ep.reqJson) + "\n\n";
      typesContent += "export interface " + resTypeName + " " + generateType(ep.resJson) + "\n\n";
      
      clientContent += "  async " + ep.methodName + "(req: types." + reqTypeName + "): Promise<types." + resTypeName + "> {\n";
      clientContent += "    return this.client.request('" + ep.method + "', '" + ep.path + "', req);\n";
      clientContent += "  }\n\n";
    }
    clientContent += "}\n\n";
  }

  clientContent += "export class B2BClient {\n";
  for (const ns of Object.keys(namespaces)) {
    clientContent += "  public " + ns + ": " + capitalize(ns) + "Client;\n";
  }
  clientContent += "\n  constructor(opts: { apiKey: string, baseUrl?: string }) {\n";
  clientContent += "    const apiClient = new FabricApiClient(opts);\n";
  for (const ns of Object.keys(namespaces)) {
    clientContent += "    this." + ns + " = new " + capitalize(ns) + "Client(apiClient);\n";
  }
  clientContent += "  }\n}\n";

  const apiContent = `
export class FabricApiClient {
  private apiKey: string;
  private baseUrl: string;

  constructor(opts: { apiKey: string, baseUrl?: string }) {
    this.apiKey = opts.apiKey;
    this.baseUrl = opts.baseUrl || 'http://localhost:8080';
  }

  async request(method: string, path: string, body?: any) {
    const res = await fetch(this.baseUrl + path, {
      method,
      headers: {
        'Content-Type': 'application/json',
        'Authorization': 'Bearer ' + this.apiKey
      },
      body: body && method !== 'GET' ? JSON.stringify(body) : undefined
    });
    if (!res.ok) {
      throw new Error('API Error: ' + res.status + ' ' + res.statusText);
    }
    return res.json();
  }
}
`;

  fs.writeFileSync(path.join(SDK_DIR, 'src', 'types.ts'), typesContent);
  fs.writeFileSync(path.join(SDK_DIR, 'src', 'client.ts'), clientContent);
  fs.writeFileSync(path.join(SDK_DIR, 'src', 'api.ts'), apiContent);
  fs.writeFileSync(path.join(SDK_DIR, 'src', 'index.ts'), "export * from './types';\nexport * from './client';\n");
  
  const pkg = {
    name: "@b2b/sdk",
    version: "1.0.0",
    main: "dist/index.js",
    types: "dist/index.d.ts",
    scripts: {
      build: "tsc"
    },
    devDependencies: {
      typescript: "^5.0.0"
    }
  };
  fs.writeFileSync(path.join(SDK_DIR, 'package.json'), JSON.stringify(pkg, null, 2));
  
  const tsconfig = {
    compilerOptions: {
      target: "es2020",
      module: "commonjs",
      declaration: true,
      outDir: "./dist",
      strict: true,
      skipLibCheck: true
    },
    include: ["src"]
  };
  fs.writeFileSync(path.join(SDK_DIR, 'tsconfig.json'), JSON.stringify(tsconfig, null, 2));

  console.log("Generated SDK for " + endpoints.length + " endpoints in " + Object.keys(namespaces).length + " namespaces.");
}

function generateType(obj) {
  if (obj === null || obj === undefined) return '{ [key: string]: any }';
  if (Array.isArray(obj)) {
    return obj.length > 0 ? generateType(obj[0]) + "[]" : 'any[]';
  }
  if (typeof obj !== 'object') return 'any';
  
  let type = '{\n';
  for (const [k, v] of Object.entries(obj)) {
    if (k.includes('-') || k.includes(' ')) {
      type += "  '" + k + "': ";
    } else {
      type += "  " + k + ": ";
    }
    
    if (v === null) {
      type += 'any;\n';
    } else if (Array.isArray(v)) {
      type += (v.length > 0 ? generateType(v[0]) : 'any') + "[];\n";
    } else if (typeof v === 'object') {
      type += generateType(v) + ";\n";
    } else {
      type += typeof v + ";\n";
    }
  }
  type += '}';
  return type;
}

function capitalize(s) {
  return s.charAt(0).toUpperCase() + s.slice(1);
}

const files = findBlueprintFiles(BACKEND_DIR);
console.log("Found " + files.length + " blueprint files.");
const endpoints = parseBlueprints(files);
generateSDK(endpoints);
