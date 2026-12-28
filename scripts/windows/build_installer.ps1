<#
.SYNOPSIS
    Builds the branded Windows NSIS installer (PlokPlok-<version>-windows-x64-setup.exe).

.DESCRIPTION
    Stages PlokPlok.scr from plokplok-screensaver.exe, optionally signs binaries when
    WINDOWS_SIGN_PFX_PATH and WINDOWS_CERT_PASSWORD environment variables are provided,
    and compiles packaging\windows\plokplok.nsi using makensis.exe.
#>
[CmdletBinding()]
param(
    [string]$Version = "",
    [ValidateSet("release", "debug")]
    [string]$Profile = "release",
    [string]$OutDir = "target/windows-installer",
    [string]$BinDir = "",
    [switch]$SkipBuild
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Push-Location $RepoRoot
try {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $cargoToml = Get-Content -Raw (Join-Path $RepoRoot "Cargo.toml")
        if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
            $Version = $Matches[1]
        } else {
            throw "Could not extract workspace version from Cargo.toml"
        }
    }

    if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)(-[0-9A-Za-z.-]+)?$') {
        throw "Version '$Version' is not valid SemVer (expected MAJOR.MINOR.PATCH[-prerelease])"
    }
    $ViVersion = "$($Matches[1]).$($Matches[2]).$($Matches[3]).0"

    if (-not $SkipBuild) {
        $buildArgs = @("build", "-p", "plokplok-gui", "-p", "plokplok-screensaver")
        if ($Profile -eq "release") {
            $buildArgs += "--release"
        }
        Write-Host "Building Windows binaries: cargo $($buildArgs -join ' ')"
        & cargo @buildArgs
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE"
        }
    }

    if ([string]::IsNullOrWhiteSpace($BinDir)) {
        $BinDir = Join-Path $RepoRoot (Join-Path "target" $Profile)
    } else {
        $BinDir = (Resolve-Path $BinDir).Path
    }

    $GuiExe = Join-Path $BinDir "plokplok.exe"
    $ScreensaverExe = Join-Path $BinDir "plokplok-screensaver.exe"
    if (-not (Test-Path -LiteralPath $GuiExe -PathType Leaf)) {
        throw "Missing GUI executable: $GuiExe"
    }
    if (-not (Test-Path -LiteralPath $ScreensaverExe -PathType Leaf)) {
        throw "Missing screensaver executable: $ScreensaverExe"
    }

    $ResolvedOutDir = if ([System.IO.Path]::IsPathRooted($OutDir)) {
        $OutDir
    } else {
        Join-Path $RepoRoot $OutDir
    }
    New-Item -ItemType Directory -Force -Path $ResolvedOutDir | Out-Null

    $ScrStaging = Join-Path $ResolvedOutDir "PlokPlok.scr"
    Copy-Item -LiteralPath $ScreensaverExe -Destination $ScrStaging -Force

    function Invoke-OptionalAuthenticodeSign {
        param([Parameter(Mandatory = $true)][string]$TargetPath)

        $pfxPath = $env:WINDOWS_SIGN_PFX_PATH
        $pfxPass = $env:WINDOWS_CERT_PASSWORD
        if ([string]::IsNullOrWhiteSpace($pfxPath) -or [string]::IsNullOrWhiteSpace($pfxPass)) {
            return
        }
        if (-not (Test-Path -LiteralPath $pfxPath -PathType Leaf)) {
            throw "WINDOWS_SIGN_PFX_PATH does not exist: $pfxPath"
        }

        $signTool = Get-Command "signtool.exe" -ErrorAction SilentlyContinue
        if (-not $signTool) {
            $kits = Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin" -Filter "signtool.exe" -Recurse -ErrorAction SilentlyContinue |
                Where-Object { $_.FullName -like "*\x64\signtool.exe" } |
                Sort-Object FullName -Descending |
                Select-Object -First 1
            if ($kits) {
                $signTool = $kits
            }
        }
        if (-not $signTool) {
            throw "Signing secrets are configured, but signtool.exe was not found"
        }

        $signToolPath = if ($signTool.PSObject.Properties['Source']) { $signTool.Source } else { $signTool.FullName }
        $timestampUrl = if ([string]::IsNullOrWhiteSpace($env:WINDOWS_TIMESTAMP_URL)) {
            "http://timestamp.digicert.com"
        } else {
            $env:WINDOWS_TIMESTAMP_URL
        }

        Write-Host "Signing $TargetPath with Authenticode..."
        & $signToolPath sign /f $pfxPath /p $pfxPass /fd SHA256 /tr $timestampUrl /td SHA256 $TargetPath
        if ($LASTEXITCODE -ne 0) {
            throw "signtool failed for $TargetPath with exit code $LASTEXITCODE"
        }
    }

    Invoke-OptionalAuthenticodeSign -TargetPath $GuiExe
    Invoke-OptionalAuthenticodeSign -TargetPath $ScrStaging

    $makensis = Get-Command "makensis.exe" -ErrorAction SilentlyContinue
    $makensisPath = if ($makensis) {
        $makensis.Source
    } else {
        @(
            "${env:ProgramFiles(x86)}\NSIS\makensis.exe",
            "${env:ProgramFiles}\NSIS\makensis.exe",
            "C:\ProgramData\chocolatey\bin\makensis.exe"
        ) | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
    }

    if ([string]::IsNullOrWhiteSpace($makensisPath)) {
        throw "makensis.exe was not found on PATH or standard NSIS locations. Install NSIS 3.x (e.g. 'choco install nsis')."
    }

    $OutFile = Join-Path $ResolvedOutDir "PlokPlok-$Version-windows-x64-setup.exe"
    $NsiScript = Join-Path $RepoRoot "packaging\windows\plokplok.nsi"

    Write-Host "Compiling NSIS installer -> $OutFile"
    & $makensisPath `
        "/V3" `
        "/DPRODUCT_VERSION=$Version" `
        "/DPRODUCT_VI_VERSION=$ViVersion" `
        "/DBIN_DIR=$BinDir" `
        "/DSCR_STAGING=$ScrStaging" `
        "/DOUT_FILE=$OutFile" `
        $NsiScript
    if ($LASTEXITCODE -ne 0) {
        throw "makensis failed with exit code $LASTEXITCODE"
    }

    if (-not (Test-Path -LiteralPath $OutFile -PathType Leaf) -or (Get-Item -LiteralPath $OutFile).Length -le 0) {
        throw "NSIS installer was not created or is empty: $OutFile"
    }

    Invoke-OptionalAuthenticodeSign -TargetPath $OutFile

    Write-Host "Successfully built Windows installer: $OutFile"
} finally {
    Pop-Location
}
