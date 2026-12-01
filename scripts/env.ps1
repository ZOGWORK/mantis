# Locate Cargo and CMake (VS 17/18 BuildTools, standalone CMake, or vswhere) on Windows.
if (Test-Path "$env:USERPROFILE\.cargo\bin") {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;" + $env:PATH
}
if (-not (Get-Command cmake -ErrorAction SilentlyContinue)) {
    $cmakeDir = $null
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vswhere) {
        $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.CMake.Project -property installationPath 2>$null | Select-Object -First 1
        if ($vsPath) {
            $candidate = Join-Path $vsPath "Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin"
            if (Test-Path (Join-Path $candidate "cmake.exe")) {
                $cmakeDir = $candidate
            }
        }
    }
    if (-not $cmakeDir) {
        $roots = @($env:ProgramFiles, ${env:ProgramFiles(x86)}) | Where-Object { $_ } | Select-Object -Unique
        $candidates = @()
        foreach ($root in $roots) {
            foreach ($ver in @("18", "2022")) {
                foreach ($ed in @("BuildTools", "Community", "Professional", "Enterprise")) {
                    $candidates += (Join-Path $root "Microsoft Visual Studio\$ver\$ed\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin")
                }
            }
            $candidates += (Join-Path $root "CMake\bin")
        }
        $cmakeDir = $candidates | Where-Object { Test-Path (Join-Path $_ "cmake.exe") } | Select-Object -First 1
    }
    if ($cmakeDir) {
        $env:PATH = "$cmakeDir;" + $env:PATH
    }
}
