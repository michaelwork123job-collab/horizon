@echo off
setlocal EnableExtensions DisableDelayedExpansion
cd /d "%~dp0"
if not exist "horizon-client.exe" (
  echo Falta horizon-client.exe nesta pasta.
  pause
  exit /b 1
)
set "RC_RES="
set "RC_OLD=%LOCALAPPDATA%\HorizonOfflineTest\28dd8299b5bfb6fee5340fd33fc538d38bca3919"
if exist "%RC_OLD%\source\.local\horizon-client\26.3\horizon-resources.json" set "RC_RES=%RC_OLD%\source\.local\horizon-client\26.3"
if not defined RC_RES if exist "%LOCALAPPDATA%\RustCraft\source\28dd8299b5bfb6fee5340fd33fc538d38bca3919\.local\horizon-client\26.3\horizon-resources.json" set "RC_RES=%LOCALAPPDATA%\RustCraft\source\28dd8299b5bfb6fee5340fd33fc538d38bca3919\.local\horizon-client\26.3"
if not defined RC_RES (
  echo Localize a pasta de recursos 26.3 preparada anteriormente.
  for /f "usebackq delims=" %%P in (`powershell -NoProfile -Command "Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description='Recursos Horizon 26.3'; if($d.ShowDialog() -eq 'OK'){$d.SelectedPath}"`) do set "RC_RES=%%P"
)
if not defined RC_RES exit /b 1
if not exist "%RC_RES%\horizon-resources.json" (
  echo Pasta de recursos invalida.
  pause
  exit /b 1
)
set "RC_HOME=%LOCALAPPDATA%\RustCraft\classic-preview"
if not exist "%RC_HOME%" mkdir "%RC_HOME%"
set "HORIZON_HOME=%RC_HOME%"
set "HORIZON_TELEMETRY_URL=off"
set "HORIZON_SESSION_FILE="
set "HORIZON_ACCOUNT_SESSIONS="
set "HORIZON_LAUNCHER_EXE="
set "HORIZON_SUPERVISED="
echo PREVIEW experimental: terreno classico, regras e recursos 26.3. Use em VM isolada sem credenciais.
echo Seus mundos existentes nao serao usados.
"%~dp0horizon-client.exe" --developer-single-player --legacy-flat-preview --resources "%RC_RES%" --game-dir "%RC_HOME%" --home "%RC_HOME%"
if errorlevel 1 pause
