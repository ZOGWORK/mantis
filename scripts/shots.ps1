# Capture Mantis UI screenshots on Windows outside the repository.
# Usage: .\scripts\shots.ps1 [-State "theme=dark,tab=parts,chat=sample"] [-Size "1440x900"] [-Do ""] [-OutDir "$env:TEMP\mantis-shots"]
param(
    [string]$State = "theme=dark,tab=parts,chat=sample",
    [string]$Size = "1440x900",
    [string]$Do = "",
    [string]$OutDir = (Join-Path $env:TEMP "mantis-shots"),
    [string]$Name = "shot.png"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutFile = Join-Path $OutDir $Name

# Ensure cargo and CMake are on PATH
$env:PATH = "$env:USERPROFILE\.cargo\bin;C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;" + $env:PATH

cargo build --release -p mantis-app
if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed with exit code $LASTEXITCODE"
}
$Exe = Join-Path $RepoRoot "target\release\mantis.exe"
if (-not (Test-Path $Exe)) {
    throw "mantis.exe not found at $Exe"
}

$env:MANTIS_SNAPSHOT = $OutFile
$env:MANTIS_STATE = $State
$env:MANTIS_SIZE = $Size
if ($Do) {
    $env:MANTIS_DO = $Do
} else {
    Remove-Item Env:MANTIS_DO -ErrorAction SilentlyContinue
}

Remove-Item -Force $OutFile -ErrorAction SilentlyContinue
& $Exe
if ($LASTEXITCODE -ne 0) {
    throw "mantis.exe exited with code $LASTEXITCODE"
}
if (-not (Test-Path $OutFile)) {
    throw "Snapshot was not created at $OutFile"
}

Write-Host "Captured: $OutFile"
Write-Host "Attach to PR with: gh pr create --attach '$OutFile#Mantis Windows ($State)'"
