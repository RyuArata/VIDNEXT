$ErrorActionPreference = "SilentlyContinue"
$InstallDir = Join-Path $env:LOCALAPPDATA "VIDNEXT"
$StartMenuLink = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\VIDNEXT.lnk"
$DesktopLink = Join-Path ([Environment]::GetFolderPath("Desktop")) "VIDNEXT.lnk"
$RegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VIDNEXT"

Write-Host "Menghapus instalasi VIDNEXT..."
Remove-Item $StartMenuLink -Force
Remove-Item $DesktopLink -Force
Remove-Item $RegPath -Recurse -Force
Remove-Item $InstallDir -Recurse -Force

$Purge = Read-Host "Hapus juga data konfigurasi & cache thumbnail? [y/N]"
if ($Purge -match "^[Yy]$") {
    Remove-Item (Join-Path $env:APPDATA "crimson-player") -Recurse -Force
    Remove-Item (Join-Path $env:LOCALAPPDATA "crimson-player") -Recurse -Force
    Write-Host "  -> Konfigurasi & cache thumbnail dihapus."
}

Write-Host "VIDNEXT berhasil dihapus dari Windows."
