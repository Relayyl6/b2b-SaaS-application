Write-Host "Syncing SDK types with Rust backend..." -ForegroundColor Cyan

Write-Host "1. Generating OpenAPI spec from Rust..." -ForegroundColor Yellow
cd ../rust-backend
$env:DUMP_OPENAPI="1"
cargo run -p analytics --bin analytics
if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to dump OpenAPI spec" -ForegroundColor Red
    exit 1
}

Write-Host "2. Generating TypeScript interfaces..." -ForegroundColor Yellow
cd ../sdk

$openapi = Get-Content openapi.json -Raw
$openapi = $openapi -replace '#/components/schemas/[a-zA-Z0-9_.]+\.([^.]+)"', '#/components/schemas/$1"'
Set-Content openapi.json -Value $openapi

npx openapi-typescript ./openapi.json -o src/api-types.ts
if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to generate TypeScript types" -ForegroundColor Red
    exit 1
}

Write-Host "3. Building the SDK..." -ForegroundColor Yellow
npm run build

Write-Host "Done! Your SDK is perfectly in sync with the backend." -ForegroundColor Green
