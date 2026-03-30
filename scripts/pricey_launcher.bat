@echo off
set SCRIPT_DIR=%~dp0

if exist "%SCRIPT_DIR%..\\_build\\prod\\rel\\my_app" (
    set RELEASE_DIR=%SCRIPT_DIR%..\\_build\\prod\\rel\\my_app
) else if exist "%SCRIPT_DIR%..\\Resources\\my_app" (
    set RELEASE_DIR=%SCRIPT_DIR%..\\Resources\\my_app
)

"%RELEASE_DIR%\\bin\\my_app.bat" start