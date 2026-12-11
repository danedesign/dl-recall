# DL Recall installer / uninstaller. Per-user: no admin rights needed.
#   install:   powershell -ExecutionPolicy Bypass -File install.ps1
#   uninstall: powershell -ExecutionPolicy Bypass -File install.ps1 -Uninstall
# Captures and settings in Pictures\DL Recall and %APPDATA%\DL Recall are kept on uninstall.
param([switch]$Uninstall)

$ErrorActionPreference = 'Stop'
$Version     = '0.1.3'
$InstallDir  = Join-Path $env:LOCALAPPDATA 'Programs\DL Recall'
$StartMenu   = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
$Shortcut    = Join-Path $StartMenu 'DL Recall.lnk'
$DesktopLink = Join-Path ([Environment]::GetFolderPath('Desktop')) 'DL Recall.lnk'
$UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\DLRecall'
$RunKey      = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$Source      = $PSScriptRoot
$Exe         = Join-Path $InstallDir 'dl-recall.exe'

Add-Type -AssemblyName System.Windows.Forms

function Stop-DlRecall {
    Get-Process -Name 'dl-recall' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
}

if ($Uninstall) {
    Stop-DlRecall
    Remove-Item $Shortcut -Force -ErrorAction SilentlyContinue
    Remove-Item $DesktopLink -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty -Path $RunKey -Name 'DL Recall' -ErrorAction SilentlyContinue
    Remove-Item $UninstallKey -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $InstallDir -Recurse -Force -ErrorAction SilentlyContinue
    [System.Windows.Forms.MessageBox]::Show(
        "DL Recall was removed.`n`nYour captures (Pictures\DL Recall) and settings (%APPDATA%\DL Recall) were kept.",
        'DL Recall') | Out-Null
    exit 0
}

# Install (or upgrade in place).
Stop-DlRecall
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item (Join-Path $Source 'dl-recall.exe') $InstallDir -Force
Copy-Item (Join-Path $Source 'README.md') $InstallDir -Force
Copy-Item (Join-Path $Source 'install.ps1') $InstallDir -Force

# Start menu and Desktop shortcuts.
New-Item -ItemType Directory -Force -Path $StartMenu | Out-Null
$shell = New-Object -ComObject WScript.Shell
foreach ($path in @($Shortcut, $DesktopLink)) {
    $link = $shell.CreateShortcut($path)
    $link.TargetPath = $Exe
    $link.WorkingDirectory = $InstallDir
    $link.Description = 'DL Recall'
    $link.IconLocation = "$Exe,0"
    $link.Save()
}

# Entry in Settings > Apps > Installed apps.
New-Item -Path $UninstallKey -Force | Out-Null
$uninstallCmd = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$InstallDir\install.ps1`" -Uninstall"
Set-ItemProperty -Path $UninstallKey -Name 'DisplayName'     -Value 'DL Recall'
Set-ItemProperty -Path $UninstallKey -Name 'DisplayVersion'  -Value $Version
Set-ItemProperty -Path $UninstallKey -Name 'Publisher'       -Value 'DL'
Set-ItemProperty -Path $UninstallKey -Name 'InstallLocation' -Value $InstallDir
Set-ItemProperty -Path $UninstallKey -Name 'DisplayIcon'     -Value $Exe
Set-ItemProperty -Path $UninstallKey -Name 'UninstallString' -Value $uninstallCmd
Set-ItemProperty -Path $UninstallKey -Name 'NoModify'        -Value 1 -Type DWord
Set-ItemProperty -Path $UninstallKey -Name 'NoRepair'        -Value 1 -Type DWord

[System.Windows.Forms.MessageBox]::Show(
    "DL Recall $Version is installed.`n`nOpen it from the Desktop or Start menu. If it doesn't appear in Start yet, sign out and back in.`n`nStart at boot can be turned on from its tray menu.",
    'DL Recall') | Out-Null
