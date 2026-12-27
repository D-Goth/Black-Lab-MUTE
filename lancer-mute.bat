@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0"

net session >nul 2>&1
if errorlevel 1 goto elevation

set "EXE="
if exist "%~dp0black-lab-mute.exe" set "EXE=%~dp0black-lab-mute.exe"
if not defined EXE if exist "%~dp0target\release\black-lab-mute.exe" set "EXE=%~dp0target\release\black-lab-mute.exe"
if not defined EXE goto introuvable

if "%~1"=="" (
    start "" "%EXE%"
    exit /b 0
)

start /wait "" "%EXE%" --cli %*
set "CODE=%errorlevel%"
echo.
echo Code de sortie : %CODE%
if not "%CODE%"=="0" pause
exit /b %CODE%

:elevation
set "VBS=%TEMP%\mute-elevation.vbs"
> "%VBS%" echo Set shell = CreateObject("Shell.Application")
>> "%VBS%" echo shell.ShellExecute "cmd.exe", "/k ""%~f0"" %*", "%~dp0", "runas", 1
cscript //nologo "%VBS%"
del "%VBS%" >nul 2>&1
exit /b 0

:introuvable
echo black-lab-mute.exe est introuvable : placez ce fichier a cote de l'application.
pause
exit /b 1
