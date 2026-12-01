# Capture Mantis UI screenshots on Windows outside the repository.
# Usage: .\scripts\shots.ps1 [-State "theme=dark,tab=parts,chat=sample"] [-Size "1440x900"] [-Do ""] [-OutDir "$env:TEMP\mantis-shots"] [-TimeoutSeconds 120]
param(
    [string]$State = "theme=dark,tab=parts,chat=sample",
    [string]$Size = "1440x900",
    [string]$Do = "",
    [string]$OutDir = (Join-Path $env:TEMP "mantis-shots"),
    [string]$Name = "shot.png",
    [ValidateRange(1, 3600)]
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
$preserveTmp = $false
$keepLockHeld = $false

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
    $timeoutMs = $TimeoutSeconds * 1000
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
    if (-not $proc.WaitForExit(5000)) {
        throw "mantis.exe (PID $($proc.Id)) did not finalize exit within 5s"
    }
    if ($proc.ExitCode -ne 0) {
        throw "mantis.exe exited with code $($proc.ExitCode)"
    }
    if (-not (Test-Path $tmpOut)) {
        throw "Snapshot was not created at $tmpOut"
    }

    try {
        Move-Item -Force -Path $tmpOut -Destination $OutFile
    } catch {
        $preserveTmp = $true
        Write-Warning "Failed to publish screenshot to ${OutFile}; preserved capture at $tmpOut"
        throw
    }

    Write-Host "Captured: $OutFile"
    Write-Host "Attach to PR with: gh pr create --attach '$OutFile#Mantis Windows ($State)'"
} finally {
    if ($null -ne $proc -and -not $proc.HasExited) {
        try {
            $proc.Kill()
            if (-not $proc.WaitForExit(5000)) {
                $preserveTmp = $true
                $keepLockHeld = $true
                Write-Warning "mantis.exe (PID $($proc.Id)) is still running; preserving $tmpOut and keeping lock"
            }
        } catch {
            $proc.Refresh()
            if (-not $proc.HasExited) {
                $preserveTmp = $true
                $keepLockHeld = $true
                Write-Warning "Failed to terminate mantis.exe (PID $($proc.Id)): $($_.Exception.Message); preserving $tmpOut"
            }
        }
    }
    if (-not $preserveTmp -and (Test-Path $tmpOut)) {
        try {
            Remove-Item -Force $tmpOut -ErrorAction Stop
        } catch {
            Write-Warning "Failed to remove temporary screenshot at ${tmpOut}: $($_.Exception.Message)"
        }
    }
    foreach ($entry in $savedEnv.GetEnumerator()) {
        if ($null -eq $entry.Value) {
            Remove-Item "Env:$($entry.Key)" -ErrorAction SilentlyContinue
        } else {
            Set-Item "Env:$($entry.Key)" $entry.Value
        }
    }
    if (-not $keepLockHeld -and $null -ne $lockStream) {
        $lockStream.Dispose()
    }
    Set-Location $prevLocation
}
