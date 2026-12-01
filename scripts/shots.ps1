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

if ([string]::IsNullOrWhiteSpace($Name) -or ([System.IO.Path]::GetExtension($Name) -ine ".png") -or [string]::IsNullOrWhiteSpace([System.IO.Path]::GetFileNameWithoutExtension($Name))) {
    throw "Screenshot -Name '$Name' must be a filename ending in .png (for example, shot.png)."
}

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
[System.IO.Directory]::CreateDirectory($outParent) | Out-Null
$tmpOut = Join-Path $outParent (".tmp-" + [guid]::NewGuid().ToString("N") + "-" + (Split-Path -Leaf $OutFile))
$pidPath = "$OutFile.pid"
$lockStream = $null
$proc = $null
$ownsPidFile = $false
$orphanRunning = $false
$preserveTmp = $false

try {
    $lockPath = "$OutFile.lock"
    $lockStream = [System.IO.File]::Open(
        $lockPath,
        [System.IO.FileMode]::OpenOrCreate,
        [System.IO.FileAccess]::ReadWrite,
        [System.IO.FileShare]::None
    )

    if (Test-Path -LiteralPath $pidPath) {
        $marker = ([System.IO.File]::ReadAllText($pidPath)).Trim()
        $parts = $marker -split "\|", 2
        $oldPid = 0
        $oldStartTicks = [int64]0
        if ([int]::TryParse($parts[0], [ref]$oldPid) -and $oldPid -gt 0) {
            if ($parts.Count -gt 1) {
                [void][int64]::TryParse($parts[1], [ref]$oldStartTicks)
            }
            $existing = Get-Process -Id $oldPid -ErrorAction SilentlyContinue
            if ($null -ne $existing -and -not $existing.HasExited -and $existing.ProcessName -eq "mantis") {
                $sameInstance = $true
                if ($oldStartTicks -gt 0) {
                    try {
                        $sameInstance = ($existing.StartTime.ToFileTimeUtc() -eq $oldStartTicks)
                    } catch {
                        $sameInstance = $false
                    }
                }
                if ($sameInstance) {
                    throw "Previous mantis.exe capture process (PID $oldPid) for $OutFile is still running; terminate it before rerunning."
                }
            }
        }
        Remove-Item -LiteralPath $pidPath -Force -ErrorAction Stop
    }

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
    if (-not (Test-Path -LiteralPath $Exe)) {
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
    $procStartTicks = [int64]0
    try {
        if (-not $proc.HasExited) {
            $procStartTicks = $proc.StartTime.ToFileTimeUtc()
        }
    } catch {
        $procStartTicks = [int64]0
    }
    [System.IO.File]::WriteAllText($pidPath, "$($proc.Id)|$procStartTicks")
    $ownsPidFile = $true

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
    if (-not (Test-Path -LiteralPath $tmpOut)) {
        throw "Snapshot was not created at $tmpOut"
    }

    try {
        Move-Item -Force -LiteralPath $tmpOut -Destination $OutFile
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
                $orphanRunning = $true
                $preserveTmp = $true
                Write-Warning "mantis.exe (PID $($proc.Id)) is still running; recorded PID in $pidPath to block reruns and preserved $tmpOut"
            }
        } catch {
            $proc.Refresh()
            if (-not $proc.HasExited) {
                $orphanRunning = $true
                $preserveTmp = $true
                Write-Warning "Failed to terminate mantis.exe (PID $($proc.Id)): $($_.Exception.Message); recorded PID in $pidPath and preserved $tmpOut"
            }
        }
    }
    if ($ownsPidFile -and -not $orphanRunning -and (Test-Path -LiteralPath $pidPath)) {
        try {
            Remove-Item -LiteralPath $pidPath -Force -ErrorAction Stop
        } catch {
            Write-Warning "Failed to remove screenshot PID marker at ${pidPath}: $($_.Exception.Message)"
        }
    }
    if (-not $preserveTmp -and (Test-Path -LiteralPath $tmpOut)) {
        try {
            Remove-Item -LiteralPath $tmpOut -Force -ErrorAction Stop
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
    if ($null -ne $lockStream) {
        $lockStream.Dispose()
    }
    Set-Location $prevLocation
}
