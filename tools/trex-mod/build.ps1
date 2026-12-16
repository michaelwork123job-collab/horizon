$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Rust/Cargo não está instalado.' }
cargo horizon-mod build --wasm
if ($LASTEXITCODE -ne 0) { throw 'Falha de compilação: confira o SDK, a ABI e os erros acima.' }
$hmod = 'target/horizon-mod/trex.hmod'
if (-not (Test-Path $hmod)) { throw 'O build não produziu o HMOD esperado.' }
cargo horizon-mod check $hmod
if ($LASTEXITCODE -ne 0) { throw 'HMOD reprovado na validação.' }
Write-Host "Arquivo produzido: $hmod"
