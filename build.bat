@echo off
cargo build --release
if errorlevel 1 exit /b 1
echo.
echo ไฟล์โปรแกรมอยู่ที่ target\release\type-trainer.exe
pause
