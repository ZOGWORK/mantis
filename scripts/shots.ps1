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

$savedEnv = @{}
foreach ($var in @("PATH", "MANTIS_SNAPSHOT", "MANTIS_STATE", "MANTIS_SIZE", "MANTIS_DO")) {
    $savedEnv[$var] = [Environment]::GetEnvironmentVariable($var, "Process")
}

try {
    . (Join-Path $PSScriptRoot "env.ps1")

    cargo build --release -p mantis-app
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }
    $metaJson = cargo metadata --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed with exit code $LASTEXITCODE"
    }
    $targetDir = ($metaJson | ConvertFrom-Json).target_directory
    $Exe = Join-Path (Join-Path $targetDir "release") "mantis.exe"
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
} finally {
    foreach ($entry in $savedEnv.GetEnumerator()) {
        if ($null -eq $entry.Value) {
            Remove-Item "Env:$($entry.Key)" -ErrorAction SilentlyContinue
        } else {
            Set-Item "Env:$($entry.Key)" $entry.Value
        }
    }
}

Write-Host "Captured: $OutFile"
Write-Host "Attach to PR with: gh pr create --attach '$OutFile#Mantis Windows ($State)'"
