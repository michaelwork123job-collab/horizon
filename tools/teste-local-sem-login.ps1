# Runs Horizon's existing developer-only single-player mode with local owned resources.
# Use inside a clean, offline VM. A separate data directory is not a security sandbox.
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$Checkout,
    [Parameter(Mandatory=$true)][string]$Launcher,
    [Parameter(Mandatory=$true)][string]$Client,
    [Parameter(Mandatory=$true)][string]$MinecraftDir,
    [Parameter(Mandatory=$true)][string]$ServerJar,
    [Parameter(Mandatory=$true)][string]$JavaHome,
    [Parameter(Mandatory=$true)][switch]$TrustLocalBuild
)
$ErrorActionPreference = 'Stop'
if (-not $TrustLocalBuild) { throw 'Explicit consent to execute the local build is required.' }
function ExistingPath([string]$Path, [string]$Type) {
    $p = (Resolve-Path -LiteralPath $Path).ProviderPath
    if (-not (Test-Path -LiteralPath $p -PathType $Type)) { throw "Invalid input: $Path" }
    return $p
}
function InvokeChecked([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Command failed ($LASTEXITCODE): $Program" }
}
$Checkout = ExistingPath $Checkout Container
$Launcher = ExistingPath $Launcher Leaf
$Client = ExistingPath $Client Leaf
$MinecraftDir = ExistingPath $MinecraftDir Container
$ServerJar = ExistingPath $ServerJar Leaf
$JavaHome = ExistingPath $JavaHome Container
if ((Split-Path -Leaf $Client) -ne 'horizon-client.exe') { throw 'Choose the built horizon-client.exe.' }
foreach ($name in @('versions','libraries','assets')) {
    if (-not (Test-Path -LiteralPath (Join-Path $MinecraftDir $name) -PathType Container)) {
        throw "Minecraft resource directory is missing: $name"
    }
}
if (-not (Test-Path -LiteralPath (Join-Path $JavaHome 'bin\java.exe') -PathType Leaf)) { throw 'Java executable missing.' }
$root = Join-Path ([System.IO.Path]::GetTempPath()) ('HorizonLocalTest-' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $root
$envKeys = @('HORIZON_LAUNCHER_HOME','HORIZON_HOME','HORIZON_LAUNCHER_DEVELOPER_OFFLINE','HORIZON_SESSION_FILE','HORIZON_ACCOUNT_SESSIONS','HORIZON_LAUNCHER_EXE','JAVA_HOME','HORIZON_LOCAL_PACKAGER','HORIZON_LAUNCHER_NO_SELF_UPDATE','HORIZON_TELEMETRY_URL')
$old = @{}
foreach ($key in $envKeys) { $old[$key] = [Environment]::GetEnvironmentVariable($key,'Process') }
try {
    $env:HORIZON_LAUNCHER_HOME = Join-Path $root 'launcher'
    $env:HORIZON_HOME = Join-Path $root 'game'
    $env:HORIZON_LAUNCHER_DEVELOPER_OFFLINE = '1'
    $env:JAVA_HOME = $JavaHome
    $env:HORIZON_LOCAL_PACKAGER = ExistingPath (Join-Path (Split-Path -Parent $Client) 'xtask.exe') Leaf
    $env:HORIZON_LAUNCHER_NO_SELF_UPDATE = '1'
    $env:HORIZON_TELEMETRY_URL = 'off'
    foreach ($key in @('HORIZON_SESSION_FILE','HORIZON_ACCOUNT_SESSIONS','HORIZON_LAUNCHER_EXE')) {
        [Environment]::SetEnvironmentVariable($key,$null,'Process')
    }
    Write-Host "Separate test data: $root"
    Write-Host 'No account sign-in. Keep the VM disconnected from the network.'
    # Compile the original Java exporters locally from the user's verified resources.
    $localPreparer = ExistingPath (Join-Path (Split-Path -Parent $Client) 'horizon-prepare.exe') Leaf
    InvokeChecked $localPreparer @('--root',$Checkout,'--prepare','--minecraft-dir',$MinecraftDir,'--server-jar',$ServerJar)
    $bundleOutput = & $localPreparer compile-exporters --root $Checkout
    if ($LASTEXITCODE -ne 0) { throw 'Exporter compilation failed.' }
    $bundle = ExistingPath ([string]($bundleOutput | Select-Object -Last 1)) Container
    $exporters = Join-Path $Checkout 'exporters'
    $null = New-Item -ItemType Directory -Force -Path $exporters
    foreach ($name in @('server','client','manifest.json')) {
        Copy-Item -LiteralPath (Join-Path $bundle $name) -Destination $exporters -Recurse -Force
    }
    $json = & $Launcher --json developer-install $Checkout --program $Client --trust-unsigned
    if ($LASTEXITCODE -ne 0) { throw 'Developer installation failed. Build the companion programs and exporters first.' }
    $record = ($json -join "`n") | ConvertFrom-Json
    $tag = [string]$record.version
    if ($tag -notmatch '^developer-[A-Za-z0-9._-]+$') { throw 'Unexpected developer version; refusing to launch.' }
    $versionDir = Join-Path (Join-Path $env:HORIZON_LAUNCHER_HOME 'versions') $tag
    $preparer = ExistingPath (Join-Path $versionDir 'horizon-prepare.exe') Leaf
    # Use the local preparer, not the launcher's download/prepare fallback.
    # It validates the version and pinned original file checksums.
    InvokeChecked $preparer @('--root',$versionDir,'--prepare','--minecraft-dir',$MinecraftDir,'--server-jar',$ServerJar)
    InvokeChecked $preparer @('sounds','--root',$versionDir,'--minecraft-dir',$MinecraftDir)
    InvokeChecked $Launcher @('play','--version',$tag)
} finally {
    foreach ($key in $envKeys) { [Environment]::SetEnvironmentVariable($key,$old[$key],'Process') }
    Write-Host "Test files retained at: $root"
}
