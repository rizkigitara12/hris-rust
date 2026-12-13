# Menjalankan HRIS di Windows (PowerShell).
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

# Toolchain lokal: rustup + w64devkit bila terpasang di profil pengguna.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path $cargoBin) { $env:Path = "$cargoBin;$env:Path" }
$mingwBin = Join-Path $env:USERPROFILE 'w64devkit\w64devkit\bin'
if (Test-Path $mingwBin) { $env:Path = "$mingwBin;$env:Path" }

if (-not $env:PORT) { $env:PORT = '8080' }
if (-not $env:HRIS_DATABASE_URL) { $env:HRIS_DATABASE_URL = 'sqlite://data/hris.db' }

Write-Host "HRIS Axiopro 2.0 -> http://127.0.0.1:$env:PORT"
cargo run -p hris-web
