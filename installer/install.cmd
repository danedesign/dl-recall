@echo off
rem Entry point for setup.exe: runs the PowerShell installer that sits next to this file.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1"
