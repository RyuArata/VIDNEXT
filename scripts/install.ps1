param(
    [switch]$WithShortcut,
    [switch]$NoShortcut
)

$ErrorActionPreference = "Stop"
$AppName = "VIDNEXT"
$BinName = "vidnext.exe"
$InstallDir = Join-Path $env:LOCALAPPDATA "VIDNEXT"
$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$StartMenuLink = Join-Path $StartMenuDir "VIDNEXT.lnk"
$DesktopLink = Join-Path ([Environment]::GetFolderPath("Desktop")) "VIDNEXT.lnk"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir

Write-Host "=========================================="
Write-Host "   Installer $AppName (Windows)"
Write-Host "=========================================="

$PrebuiltBin = Join-Path $RepoRoot $BinName
$TargetReleaseBin = Join-Path $RepoRoot "target\release\$BinName"
$SourceBin = $null

if (Test-Path $PrebuiltBin) {
    Write-Host "[1/3] Paket pre-built terdeteksi (tidak perlu install Rust)."
    $SourceBin = $PrebuiltBin
} elseif (Test-Path $TargetReleaseBin) {
    Write-Host "[1/3] Binary release lokal terdeteksi."
    $SourceBin = $TargetReleaseBin
} else {
    foreach ($cmd in @("cargo", "rustc", "ffmpeg")) {
        if (-not (Get-Command $cmd -ErrorAction SilentlyContinue)) {
            Write-Error "Dependensi '$cmd' tidak ditemukan. Download paket ZIP siap pakai dari GitHub Releases agar tidak perlu install Rust."
            exit 1
        }
    }
    Write-Host "[1/3] Membangun binary release $AppName..."
    Push-Location $RepoRoot
    cargo build --release
    Pop-Location
    $SourceBin = $TargetReleaseBin
}

Write-Host "[2/3] Memasang $AppName ke $InstallDir..."
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

# If installing from a bundled release ZIP, copy all bundled DLLs & assets
if (Test-Path $PrebuiltBin) {
    Get-ChildItem -Path $RepoRoot -Exclude "scripts" | Copy-Item -Destination $InstallDir -Recurse -Force
} else {
    Copy-Item $SourceBin (Join-Path $InstallDir $BinName) -Force
}

Copy-Item (Join-Path $ScriptDir "uninstall.ps1") (Join-Path $InstallDir "uninstall.ps1") -Force
if (Test-Path (Join-Path $RepoRoot "assets\vidnext-icon.svg")) {
    Copy-Item (Join-Path $RepoRoot "assets\vidnext-icon.svg") (Join-Path $InstallDir "vidnext-icon.svg") -Force
}

# Add to User PATH if not present
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
}

# Create Start Menu Shortcut (so it appears in Windows Search)
$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut($StartMenuLink)
$Shortcut.TargetPath = Join-Path $InstallDir $BinName
$Shortcut.WorkingDirectory = $InstallDir
$Shortcut.Description = "Offline Video Library & Media Player"
$Shortcut.Save()

# Register in Windows Add/Remove Programs (HKCU)
$RegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VIDNEXT"
New-Item -Path $RegPath -Force | Out-Null
Set-ItemProperty -Path $RegPath -Name "DisplayName" -Value "VIDNEXT"
Set-ItemProperty -Path $RegPath -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $RegPath -Name "UninstallString" -Value "powershell.exe -ExecutionPolicy Bypass -File `"$InstallDir\uninstall.ps1`""
Set-ItemProperty -Path $RegPath -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $RegPath -Name "NoRepair" -Value 1 -Type DWord

# Optional Desktop Shortcut prompt
Write-Host "[3/3] Pengaturan shortcut Desktop"
$Choice = ""
if ($WithShortcut) { $Choice = "y" }
elseif ($NoShortcut) { $Choice = "n" }
else { $Choice = Read-Host "Apakah kamu ingin membuat shortcut $AppName di Desktop? [y/N]" }

if ($Choice -match "^[Yy]$") {
    $DeskShortcut = $WshShell.CreateShortcut($DesktopLink)
    $DeskShortcut.TargetPath = Join-Path $InstallDir $BinName
    $DeskShortcut.WorkingDirectory = $InstallDir
    $DeskShortcut.Description = "Offline Video Library & Media Player"
    $DeskShortcut.Save()
    Write-Host "  -> Shortcut Desktop dibuat di $DesktopLink"
} else {
    Write-Host "  -> Pembuatan shortcut Desktop dilewati."
}

Write-Host ""
Write-Host "$AppName berhasil dipasang! Cari 'VIDNEXT' di Windows Start Menu atau hapus lewat Settings > Installed Apps."
