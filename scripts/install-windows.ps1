<#
.SYNOPSIS
    Installs Brim and brim-cli on Windows.

.DESCRIPTION
    Builds `brim` and `brim-cli` from the local Cargo workspace (or downloads a GitHub Release
    when -Release is specified or Cargo is unavailable), installs binaries to
    %LOCALAPPDATA%\Brim\bin, adds a Start Menu shortcut, and optionally configures startup.
#>
[CmdletBinding()]
param(
    [switch]$Release,
    [string]$Version = "latest",
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Brim\bin"),
    [switch]$Startup,
    [switch]$NoShortcut,
    [switch]$SkipPath,
    [switch]$Launch
)

$ErrorActionPreference = "Stop"

$RepoSlug = "Gariqz/brim"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir
$CargoManifest = Join-Path $RepoRoot "Cargo.toml"
$HasLocalWorkspace = Test-Path $CargoManifest
$CargoCmd = Get-Command cargo -ErrorAction SilentlyContinue

function Write-Step {
    param([string]$Message)
    Write-Host "==> $Message" -ForegroundColor Cyan
}

function Add-UserPathEntry {
    param([string]$Entry)
    $current = [Environment]::GetEnvironmentVariable("Path", "User")
    if ([string]::IsNullOrWhiteSpace($current)) {
        [Environment]::SetEnvironmentVariable("Path", $Entry, "User")
        return $true
    }
    $parts = $current.Split(";") | Where-Object { -not [string]::IsNullOrWhiteSpace($_) }
    $alreadyPresent = $parts | Where-Object { $_.TrimEnd("\") -ieq $Entry.TrimEnd("\") }
    if ($alreadyPresent) {
        return $false
    }
    $updated = ($parts + $Entry) -join ";"
    [Environment]::SetEnvironmentVariable("Path", $updated, "User")
    return $true
}

function Install-FromLocalBuild {
    param([string]$TargetBinDir)
    Write-Step "Building brim and brim-cli with Cargo (release)..."
    Push-Location $RepoRoot
    try {
        & cargo build --release --bin brim --bin brim-cli
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }

    $targetBase = if (-not [string]::IsNullOrWhiteSpace($env:CARGO_TARGET_DIR)) {
        $env:CARGO_TARGET_DIR
    }
    else {
        Join-Path $RepoRoot "target"
    }
    $releaseDir = Join-Path $targetBase "release"

    foreach ($binName in @("brim.exe", "brim-cli.exe")) {
        $src = Join-Path $releaseDir $binName
        if (-not (Test-Path $src)) {
            throw "Expected built binary not found at $src"
        }
        Copy-Item -Path $src -Destination (Join-Path $TargetBinDir $binName) -Force
    }
}

function Install-FromGitHubRelease {
    param(
        [string]$TargetBinDir,
        [string]$ReleaseVersion
    )
    $apiUrl = if ($ReleaseVersion -eq "latest") {
        "https://api.github.com/repos/$RepoSlug/releases/latest"
    }
    else {
        $tag = if ($ReleaseVersion.StartsWith("v")) { $ReleaseVersion } else { "v$ReleaseVersion" }
        "https://api.github.com/repos/$RepoSlug/releases/tags/$tag"
    }

    Write-Step "Fetching Brim release metadata ($ReleaseVersion)..."
    $headers = @{ "User-Agent" = "brim-installer" }
    $release = Invoke-RestMethod -Uri $apiUrl -Headers $headers -Method Get

    $tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("brim-install-" + [System.Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $tempRoot -Force | Out-Null

    try {
        $zipAsset = $release.assets | Where-Object {
            $_.name -match "windows" -and $_.name -match "\.zip$"
        } | Select-Object -First 1

        if ($null -ne $zipAsset) {
            $zipPath = Join-Path $tempRoot $zipAsset.name
            Write-Step "Downloading $($zipAsset.name)..."
            Invoke-WebRequest -Uri $zipAsset.browser_download_url -Headers $headers -OutFile $zipPath
            $extractDir = Join-Path $tempRoot "extract"
            Expand-Archive -Path $zipPath -DestinationPath $extractDir -Force

            $brimExe = Get-ChildItem -Path $extractDir -Recurse -Filter "brim.exe" | Select-Object -First 1
            $cliExe = Get-ChildItem -Path $extractDir -Recurse -Filter "brim-cli.exe" | Select-Object -First 1
            if ($null -eq $brimExe -or $null -eq $cliExe) {
                throw "Release archive did not contain brim.exe and brim-cli.exe"
            }
            Copy-Item -Path $brimExe.FullName -Destination (Join-Path $TargetBinDir "brim.exe") -Force
            Copy-Item -Path $cliExe.FullName -Destination (Join-Path $TargetBinDir "brim-cli.exe") -Force
            return
        }

        $brimAsset = $release.assets | Where-Object { $_.name -ieq "brim.exe" } | Select-Object -First 1
        $cliAsset = $release.assets | Where-Object { $_.name -ieq "brim-cli.exe" } | Select-Object -First 1
        if ($null -eq $brimAsset -or $null -eq $cliAsset) {
            throw "No compatible Windows release assets found in $($release.tag_name)"
        }

        Write-Step "Downloading brim.exe and brim-cli.exe..."
        Invoke-WebRequest -Uri $brimAsset.browser_download_url -Headers $headers -OutFile (Join-Path $TargetBinDir "brim.exe")
        Invoke-WebRequest -Uri $cliAsset.browser_download_url -Headers $headers -OutFile (Join-Path $TargetBinDir "brim-cli.exe")
    }
    finally {
        if (Test-Path $tempRoot) {
            Remove-Item -Path $tempRoot -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null

if (-not $Release -and $HasLocalWorkspace -and $null -ne $CargoCmd) {
    Install-FromLocalBuild -TargetBinDir $InstallDir
}
else {
    Install-FromGitHubRelease -TargetBinDir $InstallDir -ReleaseVersion $Version
}

$BrimExePath = Join-Path $InstallDir "brim.exe"
$BrimCliPath = Join-Path $InstallDir "brim-cli.exe"

if (-not $NoShortcut) {
    Write-Step "Creating Start Menu shortcut..."
    $programsDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
    New-Item -ItemType Directory -Path $programsDir -Force | Out-Null
    $shortcutPath = Join-Path $programsDir "Brim.lnk"
    $wsh = New-Object -ComObject WScript.Shell
    $shortcut = $wsh.CreateShortcut($shortcutPath)
    $shortcut.TargetPath = $BrimExePath
    $shortcut.WorkingDirectory = $InstallDir
    $shortcut.Description = "Brim — AI Coding Quota Monitor"
    $shortcut.IconLocation = "$BrimExePath,0"
    $shortcut.Save()
}

if ($Startup) {
    Write-Step "Registering Brim to launch at Windows sign-in..."
    $runKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
    if (-not (Test-Path $runKey)) {
        New-Item -Path $runKey -Force | Out-Null
    }
    Set-ItemProperty -Path $runKey -Name "Brim" -Value "`"$BrimExePath`""
}

$pathUpdated = $false
if (-not $SkipPath) {
    $pathUpdated = Add-UserPathEntry -Entry $InstallDir
}

Write-Host ""
Write-Host "Brim installed successfully!" -ForegroundColor Green
Write-Host "  App binary : $BrimExePath"
Write-Host "  CLI binary : $BrimCliPath"
if ($pathUpdated) {
    Write-Host "  User PATH  : Added $InstallDir (open a new terminal to use 'brim-cli')"
}
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Check provider discovery : & `"$BrimCliPath`" doctor"
Write-Host "  2. Launch Brim              : Start-Process `"$BrimExePath`""
Write-Host "  3. Config location          : %LOCALAPPDATA%\Brim\config.json"

if ($Launch) {
    Start-Process -FilePath $BrimExePath
}
