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
[System.IO.Directory]::CreateDirectory($resolvedOutDir) | Out-Null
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
    [System.IO.Directory]::CreateDirectory($tmpStage) | Out-Null

    Copy-Item -LiteralPath (Join-Path $ReleaseDir "mantis.exe") -Destination $tmpStage
    Copy-Item -LiteralPath (Join-Path $ReleaseDir "mantis-cli.exe") -Destination $tmpStage
    Copy-Item -LiteralPath (Join-Path $ReleaseDir "mantis-server.exe") -Destination $tmpStage
    if (Test-Path -LiteralPath "README.md") {
        Copy-Item -LiteralPath "README.md" -Destination $tmpStage
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $tmpStage,
        $tmpZip,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )

    $Stage = Join-Path $resolvedOutDir "Mantis-windows-x64"
    $ZipPath = Join-Path $resolvedOutDir "Mantis-windows-x64.zip"
    $backupStage = Join-Path $tmpRoot "prev-stage"
    $backupZip = Join-Path $tmpRoot "prev.zip"
    $publishedStage = $false
    $publishedZip = $false

    try {
        if (Test-Path -LiteralPath $Stage) {
            Move-Item -LiteralPath $Stage -Destination $backupStage
        }
        if (Test-Path -LiteralPath $ZipPath) {
            Move-Item -LiteralPath $ZipPath -Destination $backupZip
        }
        Move-Item -LiteralPath $tmpStage -Destination $Stage
        $publishedStage = $true
        Move-Item -LiteralPath $tmpZip -Destination $ZipPath
        $publishedZip = $true
    } catch {
        $restoreOk = $true
        try {
            if ($publishedStage -and (Test-Path -LiteralPath $Stage)) {
                Remove-Item -LiteralPath $Stage -Recurse -Force
            }
            if (Test-Path -LiteralPath $backupStage) {
                Move-Item -LiteralPath $backupStage -Destination $Stage
            }
        } catch {
            $restoreOk = $false
        }
        try {
            if ($publishedZip -and (Test-Path -LiteralPath $ZipPath)) {
                Remove-Item -LiteralPath $ZipPath -Force
            }
            if (Test-Path -LiteralPath $backupZip) {
                Move-Item -LiteralPath $backupZip -Destination $ZipPath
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
    if ($cleanupTemp -and (Test-Path -LiteralPath $tmpRoot)) {
        try {
            Remove-Item -LiteralPath $tmpRoot -Recurse -Force -ErrorAction Stop
        } catch {
            Write-Warning "Failed to remove temporary bundle directory at ${tmpRoot}: $($_.Exception.Message)"
        }
    }
    if ($null -ne $lockStream) {
        $lockStream.Dispose()
    }
    Set-Location $prevLocation
}
