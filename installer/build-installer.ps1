# Builds dist\DL-Recall-v<Version>-setup.exe with IExpress (built into Windows).
#   powershell -ExecutionPolicy Bypass -File installer\build-installer.ps1 -Exe <path to dl-recall.exe> -Version 0.1.2
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$Version,
    [string]$OutDir = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
if (-not $OutDir) { $OutDir = Join-Path $root 'dist' }
$stage = Join-Path $env:TEMP "dl-recall-stage-$Version"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $stage, $OutDir | Out-Null

Copy-Item $Exe (Join-Path $stage 'dl-recall.exe')
Copy-Item (Join-Path $root 'README.md') $stage
Copy-Item (Join-Path $PSScriptRoot 'install.ps1') $stage
Copy-Item (Join-Path $PSScriptRoot 'install.cmd') $stage

$target = (Resolve-Path $OutDir).Path + "\DL-Recall-v$Version-setup.exe"
Remove-Item $target -Force -ErrorAction SilentlyContinue

$sed = @'
[Version]
Class=IEXPRESS
SEDVersion=3
[Options]
PackagePurpose=InstallApp
ShowInstallProgramWindow=1
HideExtractAnimation=1
UseLongFileName=1
InsideCompressed=0
CAB_FixedSize=0
CAB_ResvCodeSigning=0
RebootMode=N
InstallPrompt=
DisplayLicense=
FinishMessage=
TargetName=__TARGET__
FriendlyName=DL Recall Setup
AppLaunched=install.cmd
PostInstallCmd=<None>
AdminQuietInstCmd=
UserQuietInstCmd=
SourceFiles=SourceFiles
[SourceFiles]
SourceFiles0=__STAGE__\
[SourceFiles0]
%FILE0%=
%FILE1%=
%FILE2%=
%FILE3%=
[Strings]
FILE0=dl-recall.exe
FILE1=README.md
FILE2=install.ps1
FILE3=install.cmd
'@
$sed = $sed.Replace('__TARGET__', $target).Replace('__STAGE__', $stage)
$sedPath = Join-Path $stage 'setup.sed'
Set-Content -Path $sedPath -Value $sed -Encoding ASCII

& "$env:SystemRoot\System32\iexpress.exe" /N /Q $sedPath | Out-Null
if (-not (Test-Path $target)) { throw "IExpress did not produce $target" }
Write-Output $target
