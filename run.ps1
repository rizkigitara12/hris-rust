# Menjalankan Alfa HRIS di Windows (PowerShell).
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

# Toolchain lokal: rustup + w64devkit bila terpasang di profil pengguna.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path $cargoBin) { $env:Path = "$cargoBin;$env:Path" }
$mingwBin = Join-Path $env:USERPROFILE 'w64devkit\w64devkit\bin'
if (Test-Path $mingwBin) { $env:Path = "$mingwBin;$env:Path" }

if (-not $env:PORT) { $env:PORT = '8080' }
if (-not $env:HRIS_DB_HOST) { $env:HRIS_DB_HOST = '127.0.0.1' }
if (-not $env:HRIS_DB_PORT) { $env:HRIS_DB_PORT = '5432' }
if (-not $env:HRIS_DB_USER) { $env:HRIS_DB_USER = 'alrust' }
if (-not $env:HRIS_DB_PASSWORD) { $env:HRIS_DB_PASSWORD = 'Albil12#' }
if (-not $env:HRIS_DB_PREFIX) { $env:HRIS_DB_PREFIX = 'alrust46' }

Write-Host "Alfa HRIS -> http://127.0.0.1:$env:PORT"
cargo run -p hris-web
