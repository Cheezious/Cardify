@echo off
setlocal EnableExtensions
cd /d "%~dp0"
set "OPEN=0"
for %%A in (%*) do (
  if /i "%%~A"=="--open" ( set "OPEN=1" ) else if /i "%%~A"=="--help" ( goto :usage ) else if /i "%%~A"=="-h" ( goto :usage ) else ( call :usage & exit /b 2 )
)
for /f "tokens=2 delims== " %%V in ('findstr /b /c:"version = " Cargo.toml') do if not defined VERSION set "VERSION=%%~V"

echo.
echo [cardify] == checking the tools
where cargo >nul 2>nul || ( echo [cardify] Rust is needed: run cardify_oc_install.bat --yes & exit /b 1 )
cargo packager --version >nul 2>nul || ( call cardify_oc_install.bat || goto :failed )

echo.
echo [cardify] == ffmpeg
if exist dist\ffmpeg\ffmpeg.exe (
  echo [cardify] using dist\ffmpeg
) else (
  where wsl >nul 2>nul && (
    echo [cardify] building Cardify's LGPL ffmpeg for Windows in WSL; it needs build-essential, nasm and mingw-w64 there
    wsl bash ffmpeg/build.sh windows-x64 dist/ffmpeg || echo [cardify] the ffmpeg build in WSL did not finish; packaging without it
  )
)
if not exist dist\ffmpeg mkdir dist\ffmpeg
if not exist dist\ffmpeg\ffmpeg.exe echo [cardify] note: no ffmpeg in dist\ffmpeg, so this package plays songs and needs an installed ffmpeg for music videos

echo.
echo [cardify] == building Cardify %VERSION%
cargo build --release || goto :failed

echo.
echo [cardify] == the installers (NSIS setup .exe and .msi)
cargo packager --release --formats nsis,wix || goto :failed

echo.
echo [cardify] == the portable zip
set "FOLDER=dist\packages\Cardify-%VERSION%-windows-x64-portable"
if exist "%FOLDER%" rmdir /s /q "%FOLDER%"
mkdir "%FOLDER%"
copy /y target\release\cardify.exe "%FOLDER%\" >nul
xcopy /e /i /q /y dist\ffmpeg "%FOLDER%\ffmpeg" >nul
copy /y README-WINDOWS.txt "%FOLDER%\" >nul
powershell -NoProfile -Command "Compress-Archive -Path '%FOLDER%' -DestinationPath '%FOLDER%.zip' -Force" || goto :failed
rmdir /s /q "%FOLDER%"

echo.
echo [cardify] done. The installers and the portable zip are in dist\packages
if "%OPEN%"=="1" start "" "dist\packages"
exit /b 0

:failed
echo.
echo [cardify] the build stopped at the step above; fix what it says and run build_app.bat again
exit /b 1

:usage
echo build_app.bat           build Cardify's Windows installers and portable zip, start to finish
echo   --open                open the folder with them when the build is done
exit /b 0
