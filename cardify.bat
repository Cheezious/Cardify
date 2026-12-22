@echo off
setlocal
cd /d "%~dp0"
set "CMD=%~1"
if "%CMD%"=="" set "CMD=run"
if /i "%CMD%"=="run" (
  if not defined CARDIFY_FFMPEG_DIR set "CARDIFY_FFMPEG_DIR=%~dp0dist\ffmpeg"
  cargo run --release
  goto :eof
)
if /i "%CMD%"=="install" ( call cardify_oc_install.bat %2 & goto :eof )
if /i "%CMD%"=="build" ( cargo build --release & goto :eof )
if /i "%CMD%"=="app" ( call build_app.bat %2 %3 & goto :eof )
if /i "%CMD%"=="doctor" (
  cargo --version
  cargo packager --version 2>nul || echo cargo-packager: missing, run cardify_oc_install.bat
  if exist dist\ffmpeg\ffmpeg.exe ( dist\ffmpeg\ffmpeg.exe -hide_banner -version | findstr /b "ffmpeg" ) else ( where ffmpeg 2>nul || echo ffmpeg: missing, songs play and music videos need it )
  goto :eof
)
if /i "%CMD%"=="clean" ( cargo clean & if /i "%~2"=="--all" rmdir /s /q dist & goto :eof )
if /i "%CMD%"=="help" goto :usage
if /i "%CMD%"=="-h" goto :usage
if /i "%CMD%"=="--help" goto :usage
echo [cardify] unknown command: %CMD%
call :usage
exit /b 2

:usage
echo cardify.bat [command]
echo   (none) ^| run      build if needed and open Cardify from this checkout
echo   install [--yes]   the same as cardify_oc_install.bat
echo   build             release build into target\release\cardify.exe
echo   app [--open]      the installers for Windows, the same as build_app.bat
echo   doctor            check Rust, cargo-packager and ffmpeg
echo   clean [--all]     remove build output (--all also dist\)
exit /b 0
