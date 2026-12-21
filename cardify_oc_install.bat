@echo off
setlocal EnableExtensions
cd /d "%~dp0"
set "YES=0"
for %%A in (%*) do (
  if /i "%%~A"=="--yes" ( set "YES=1" ) else if /i "%%~A"=="-y" ( set "YES=1" ) else if /i "%%~A"=="--help" ( goto :usage ) else if /i "%%~A"=="-h" ( goto :usage ) else ( call :usage & exit /b 2 )
)

echo.
echo [cardify] == Rust
where cargo >nul 2>nul
if errorlevel 1 (
  if "%YES%"=="1" (
    winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements || goto :norust
    echo [cardify] Rust is installed. Close this window, open a new one and run cardify_oc_install.bat again.
    exit /b 0
  )
  goto :norust
)
cargo --version
rustup show active-toolchain | findstr /i msvc >nul || echo [cardify] note: the MSVC toolchain is expected. Install "Desktop development with C++" from https://visualstudio.microsoft.com/visual-cpp-build-tools/

echo.
echo [cardify] == crates
cargo fetch || goto :failed

echo.
echo [cardify] == cargo-packager (builds the installers)
cargo packager --version >nul 2>nul || cargo install cargo-packager --locked || goto :failed
cargo packager --version

echo.
echo [cardify] == ffmpeg
if exist dist\ffmpeg\ffmpeg.exe (
  echo [cardify] already in dist\ffmpeg
) else (
  echo [cardify] Cardify's LGPL ffmpeg for Windows is cross-built on Linux or WSL with: bash ffmpeg/build.sh windows-x64 dist/ffmpeg
  echo [cardify] The release installers carry it. Without it, music videos use an ffmpeg you installed, for example: winget install Gyan.FFmpeg
)

echo.
echo [cardify] ready. Run Cardify with cardify.bat, or build the installers with build_app.bat
exit /b 0

:norust
echo [cardify] Rust is needed. Run this again with --yes to install it with winget, or get it from https://rustup.rs
exit /b 1

:failed
echo [cardify] the install stopped at the step above
exit /b 1

:usage
echo cardify_oc_install.bat   get this checkout ready to run and build Cardify on Windows
echo   --yes                  install Rust with winget without asking
exit /b 0
