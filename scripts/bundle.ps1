# Build a distributable Windows package for Mantis in target\Mantis-windows-x64.
# Usage: .\scripts\bundle.ps1 [-OutDir "target"]
param(
    [string]$OutDir = "target"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

$env:PATH = "$env:USERPROFILE\.cargo\bin;C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;" + $env:PATH

cargo build --release -p mantis-app -p mantis-cli -p mantis-store
if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed with exit code $LASTEXITCODE"
}

$Stage = Join-Path $OutDir "Mantis-windows-x64"
if (Test-Path $Stage) {
    Remove-Item -Recurse -Force $Stage
}
New-Item -ItemType Directory -Force -Path $Stage | Out-Null

Copy-Item "target\release\mantis.exe" $Stage
Copy-Item "target\release\mantis-cli.exe" $Stage
Copy-Item "target\release\mantis-server.exe" $Stage
if (Test-Path "README.md") {
    Copy-Item "README.md" $Stage
}

$ZipPath = Join-Path $OutDir "Mantis-windows-x64.zip"
if (Test-Path $ZipPath) {
    Remove-Item -Force $ZipPath
}
Compress-Archive -Path "$Stage\*" -DestinationPath $ZipPath

Write-Host "Bundled folder: $Stage"
Write-Host "Bundled archive: $ZipPath"
