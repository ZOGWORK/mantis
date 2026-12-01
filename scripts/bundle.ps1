# Build a distributable Windows package for Mantis in target\Mantis-windows-x64.
# Usage: .\scripts\bundle.ps1 [-OutDir "target"]
param(
    [string]$OutDir = "target"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$prevLocation = Get-Location
$prevPath = $env:PATH
$resolvedOutDir = if ([System.IO.Path]::IsPathRooted($OutDir)) {
    [System.IO.Path]::GetFullPath($OutDir)
} elseif ($PSBoundParameters.ContainsKey("OutDir")) {
    [System.IO.Path]::GetFullPath((Join-Path $prevLocation.Path $OutDir))
} else {
    [System.IO.Path]::GetFullPath((Join-Path $RepoRoot $OutDir))
}
$tmpRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("mantis-bundle-" + [guid]::NewGuid().ToString("N"))

try {
    Set-Location $RepoRoot
    . (Join-Path $PSScriptRoot "env.ps1")

    cargo build --release -p mantis-app -p mantis-cli -p mantis-store
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }
    $metaJson = cargo metadata --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed with exit code $LASTEXITCODE"
    }
    $targetDir = ($metaJson | ConvertFrom-Json).target_directory
    $ReleaseDir = Join-Path $targetDir "release"

    $tmpStage = Join-Path $tmpRoot "Mantis-windows-x64"
    $tmpZip = Join-Path $tmpRoot "Mantis-windows-x64.zip"
    New-Item -ItemType Directory -Force -Path $tmpStage | Out-Null

    Copy-Item (Join-Path $ReleaseDir "mantis.exe") $tmpStage
    Copy-Item (Join-Path $ReleaseDir "mantis-cli.exe") $tmpStage
    Copy-Item (Join-Path $ReleaseDir "mantis-server.exe") $tmpStage
    if (Test-Path "README.md") {
        Copy-Item "README.md" $tmpStage
    }

    Compress-Archive -Path "$tmpStage\*" -DestinationPath $tmpZip

    New-Item -ItemType Directory -Force -Path $resolvedOutDir | Out-Null
    $Stage = Join-Path $resolvedOutDir "Mantis-windows-x64"
    $ZipPath = Join-Path $resolvedOutDir "Mantis-windows-x64.zip"
    $backupStage = Join-Path $tmpRoot "prev-stage"
    $backupZip = Join-Path $tmpRoot "prev.zip"

    if (Test-Path $Stage) {
        Move-Item -Path $Stage -Destination $backupStage
    }
    try {
        Move-Item -Path $tmpStage -Destination $Stage
        if (Test-Path $ZipPath) {
            Move-Item -Path $ZipPath -Destination $backupZip
        }
        try {
            Move-Item -Path $tmpZip -Destination $ZipPath
        } catch {
            if (Test-Path $backupZip) {
                Move-Item -Path $backupZip -Destination $ZipPath -Force
            }
            throw
        }
    } catch {
        if (Test-Path $Stage) {
            Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
        }
        if (Test-Path $backupStage) {
            Move-Item -Path $backupStage -Destination $Stage -Force
        }
        throw
    }

    Write-Host "Bundled folder: $Stage"
    Write-Host "Bundled archive: $ZipPath"
} finally {
    $env:PATH = $prevPath
    Set-Location $prevLocation
    if (Test-Path $tmpRoot) {
        Remove-Item -Recurse -Force $tmpRoot -ErrorAction SilentlyContinue
    }
}
