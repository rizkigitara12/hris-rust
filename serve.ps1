# Menjalankan server Alfa HRIS secara persisten (dipakai Scheduled Task).
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$logDir = Join-Path $PSScriptRoot 'logs'
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$log = Join-Path $logDir 'app.log'

if (-not $env:PORT) { $env:PORT = '8080' }
if (-not $env:HRIS_DB_HOST) { $env:HRIS_DB_HOST = '127.0.0.1' }
if (-not $env:HRIS_DB_PORT) { $env:HRIS_DB_PORT = '5432' }
if (-not $env:HRIS_DB_USER) { $env:HRIS_DB_USER = 'alrust' }
if (-not $env:HRIS_DB_PASSWORD) { $env:HRIS_DB_PASSWORD = 'Albil12#' }
if (-not $env:HRIS_DB_NAME) { $env:HRIS_DB_NAME = 'alr46_hris' }

$exe = Join-Path $PSScriptRoot 'target\debug\hris-web.exe'
if (-not (Test-Path $exe)) {
    throw "Binary belum ada: $exe. Jalankan cargo build -p hris-web."
}

# Foreground process; Scheduled Task menjaganya tetap hidup.
& $exe *>> $log
