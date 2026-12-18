$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
cargo build --release --target wasm32-unknown-unknown --bin web
Copy-Item target\wasm32-unknown-unknown\release\web.wasm web\tinytri_web.wasm -Force
cargo build --release --bin web
Pop-Location
Write-Host "built web/tinytri_web.wasm and target/release/web.exe"
