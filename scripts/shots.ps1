# Capture Mantis UI screenshots on Windows outside the repository.
# Usage: .\scripts\shots.ps1 [-State "theme=dark,tab=parts,chat=sample"] [-Size "1440x900"] [-Do ""] [-OutDir "$env:TEMP\mantis-shots"] [-TimeoutSeconds 120]
param(
    [string]$State = "theme=dark,tab=parts,chat=sample",
    [string]$Size = "1440x900",
    [string]$Do = "",
    [string]$OutDir = (Join-Path $env:TEMP "mantis-shots"),
    [string]$Name = "shot.png",
    [int]$TimeoutSeconds = 120
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$prevLocation = Get-Location
$resolvedOutDir = if ([System.IO.Path]::IsPathRooted($OutDir)) {
    [System.IO.Path]::GetFullPath($OutDir)
} else {
    [System.IO.Path]::GetFullPath((Join-Path $prevLocation.Path $OutDir))
}

$savedEnv = @{}
foreach ($var in @("PATH", "MANTIS_SNAPSHOT", "MANTIS_STATE", "MANTIS_SIZE", "MANTIS_DO")) {
    $savedEnv[$var] = [Environment]::GetEnvironmentVariable($var, "Process")
}

$OutFile = [System.IO.Path]::GetFullPath((Join-Path $resolvedOutDir $Name))
$outParent = Split-Path -Parent $OutFile
New-Item -ItemType Directory -Force -Path $outParent | Out-Null
$tmpOut = Join-Path $outParent (".tmp-" + [guid]::NewGuid().ToString("N") + "-" + (Split-Path -Leaf $OutFile))
$lockStream = $null
$proc = $null

try {
    $lockPath = "$OutFile.lock"
    $lockStream = [System.IO.File]::Open(
        $lockPath,
        [System.IO.FileMode]::OpenOrCreate,
        [System.IO.FileAccess]::ReadWrite,
        [System.IO.FileShare]::None
    )

    Set-Location $RepoRoot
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

    $env:MANTIS_SNAPSHOT = $tmpOut
    $env:MANTIS_STATE = $State
    $env:MANTIS_SIZE = $Size
    if ($Do) {
        $env:MANTIS_DO = $Do
    } else {
        Remove-Item Env:MANTIS_DO -ErrorAction SilentlyContinue
    }

    $proc = Start-Process -FilePath $Exe -NoNewWindow -PassThru
    $null = $proc.Handle
    $timeoutMs = [Math]::Max(1, $TimeoutSeconds) * 1000
    if (-not $proc.WaitForExit($timeoutMs)) {
        $killNote = ""
        try {
            if (-not $proc.HasExited) {
                $proc.Kill()
                if (-not $proc.WaitForExit(5000)) {
                    $killNote = " (process $($proc.Id) did not exit within 5s after Kill)"
                }
            }
        } catch {
            $killNote = " (and failed to terminate process $($proc.Id): $($_.Exception.Message))"
        }
        throw "mantis.exe timed out after $TimeoutSeconds seconds while capturing $OutFile$killNote"
    }
    [void]$proc.WaitForExit(5000)
    if ($proc.ExitCode -ne 0) {
        throw "mantis.exe exited with code $($proc.ExitCode)"
    }
    if (-not (Test-Path $tmpOut)) {
        throw "Snapshot was not created at $tmpOut"
    }

    Move-Item -Force -Path $tmpOut -Destination $OutFile

    Write-Host "Captured: $OutFile"
    Write-Host "Attach to PR with: gh pr create --attach '$OutFile#Mantis Windows ($State)'"
} finally {
    if ($null -ne $proc -and -not $proc.HasExited) {
        try {
            $proc.Kill()
            [void]$proc.WaitForExit(5000)
        } catch {
        }
    }
    if (Test-Path $tmpOut) {
        Remove-Item -Force $tmpOut -ErrorAction SilentlyContinue
    }
    foreach ($entry in $savedEnv.GetEnumerator()) {
        if ($null -eq $entry.Value) {
            Remove-Item "Env:$($entry.Key)" -ErrorAction SilentlyContinue
        } else {
            Set-Item "Env:$($entry.Key)" $entry.Value
        }
    }
    if ($null -ne $lockStream) {
        $lockStream.Dispose()
    }
    Set-Location $prevLocation
}
