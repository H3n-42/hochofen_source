@echo off
setlocal enabledelayedexpansion

:: Build and flash script for Hochofen on Raspberry Pi Pico (RP2040)
:: Usage: build-flash.bat [drive-letter]
::   Example: build-flash.bat E
::   If no drive letter given, builds UF2 and prints instructions.

set "PROJECT_DIR=%~dp0"
set "TARGET=thumbv6m-none-eabi"
set "ELF=%PROJECT_DIR%target\%TARGET%\release\hochofen"
set "UF2=%PROJECT_DIR%hochofen.uf2"

echo === Building (release, %TARGET%) ===
cd /d "%PROJECT_DIR%"
cargo build --release --target %TARGET% || (
    echo BUILD FAILED
    exit /b 1
)

echo === Converting ELF to UF2 ===
elf2uf2-rs "%ELF%" "%UF2%" || (
    echo UF2 CONVERSION FAILED - is elf2uf2-rs installed?
    echo   cargo install elf2uf2-rs
    exit /b 1
)

echo === UF2 ready: %UF2% ===

if "%~1"=="" (
    echo.
    echo To flash:
    echo   1. Hold BOOTSEL on the Pico, plug USB into PC
    echo   2. Copy %UF2% to the RPI-RP2 drive
    echo   3. Right-click the drive, select Eject
    echo   4. Unplug and replug normally
    echo.
    echo Or run: build-flash.bat ^<drive-letter^>   (e.g. build-flash.bat E)
    exit /b 0
)

set "DRIVE=%~1:"
echo === Copying to %DRIVE% ===
if not exist "%DRIVE%\" (
    echo ERROR: Drive %DRIVE% not found. Is the Pico in BOOTSEL mode?
    exit /b 1
)
copy /Y "%UF2%" "%DRIVE%\" || (
    echo COPY FAILED
    exit /b 1
)

echo === Ejecting %DRIVE% ===
powershell -Command "(New-Object -ComObject Shell.Application).Namespace(17).ParseName('%DRIVE%\').InvokeVerb('Eject')" 2>nul
timeout /t 2 /nobreak >nul

echo === Done. Unplug and replug the Pico to run. ===
