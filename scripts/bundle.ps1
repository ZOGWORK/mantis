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
New-Item -ItemType Directory -Force -Path $resolvedOutDir | Out-Null
$tmpRoot = Join-Path $resolvedOutDir (".mantis-bundle-" + [guid]::NewGuid().ToString("N"))
$cleanupTemp = $true
$lockStream = $null

try {
    $lockPath = Join-Path $resolvedOutDir ".mantis-bundle.lock"
    $lockStream = [System.IO.File]::Open(
        $lockPath,
        [System.IO.FileMode]::OpenOrCreate,
        [System.IO.FileAccess]::ReadWrite,
        [System.IO.FileShare]::None
    )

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

    $Stage = Join-Path $resolvedOutDir "Mantis-windows-x64"
    $ZipPath = Join-Path $resolvedOutDir "Mantis-windows-x64.zip"
    $backupStage = Join-Path $tmpRoot "prev-stage"
    $backupZip = Join-Path $tmpRoot "prev.zip"
    $publishedStage = $false
    $publishedZip = $false

    try {
        if (Test-Path $Stage) {
            Move-Item -Path $Stage -Destination $backupStage
        }
        if (Test-Path $ZipPath) {
            Move-Item -Path $ZipPath -Destination $backupZip
        }
        Move-Item -Path $tmpStage -Destination $Stage
        $publishedStage = $true
        Move-Item -Path $tmpZip -Destination $ZipPath
        $publishedZip = $true
    } catch {
        $restoreOk = $true
        try {
            if ($publishedStage -and (Test-Path $Stage)) {
                Remove-Item -Recurse -Force $Stage
            }
            if (Test-Path $backupStage) {
                Move-Item -Path $backupStage -Destination $Stage
            }
        } catch {
            $restoreOk = $false
        }
        try {
            if ($publishedZip -and (Test-Path $ZipPath)) {
                Remove-Item -Force $ZipPath
            }
            if (Test-Path $backupZip) {
                Move-Item -Path $backupZip -Destination $ZipPath
            }
        } catch {
            $restoreOk = $false
        }
        if (-not $restoreOk) {
            $cleanupTemp = $false
            Write-Warning "Bundle rollback failed; previous backup preserved at $tmpRoot"
        }
        throw
    }

    Write-Host "Bundled folder: $Stage"
    Write-Host "Bundled archive: $ZipPath"
} finally {
    $env:PATH = $prevPath
    if ($cleanupTemp -and (Test-Path $tmpRoot)) {
        try {
            Remove-Item -Recurse -Force $tmpRoot -ErrorAction Stop
        } catch {
            Write-Warning "Failed to remove temporary bundle directory at ${tmpRoot}: $($_.Exception.Message)"
        }
    }
    if ($null -ne $lockStream) {
        $lockStream.Dispose()
    }
    Set-Location $prevLocation
}
