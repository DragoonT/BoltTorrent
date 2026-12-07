# Starts the real BoltTorrent 2 window off screen (no focus, no taskbar button), runs a script of
# steps inside its page through the WebView2 debugging port and takes screenshots.
#   tools\app-check.ps1 -Exe target\debug\bolttorrent.exe -Config <config.toml> -Steps steps.json -Out <dir>
# Use a config with its own data_dir: the check must not touch the real list.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Config,
    [Parameter(Mandatory = $true)][string]$Steps,
    [Parameter(Mandatory = $true)][string]$Out,
    [int]$Port = 9333
)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $Out | Out-Null
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$Port"
# its own WebView2 folder: the user's running BoltTorrent keeps the app's usual one, and WebView2
# refuses a second instance there with other browser arguments
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $Out "webview2"
$p = Start-Process -FilePath $Exe -ArgumentList @("--config", $Config, "--offscreen") -WindowStyle Hidden -PassThru `
    -RedirectStandardError (Join-Path $Out "stderr.txt") -RedirectStandardOutput (Join-Path $Out "stdout.txt")
try {
    Start-Sleep -Seconds 3
    if ($p.HasExited) { throw "the app exited: $(Get-Content (Join-Path $Out 'stderr.txt') -Raw)" }
    & node (Join-Path $PSScriptRoot "app-check.mjs") $Port $Steps $Out
    $code = $LASTEXITCODE
}
finally {
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
    # only the WebView2 processes of this check (they run on its own folder)
    $mine = Join-Path $Out "webview2"
    Start-Sleep -Milliseconds 500
    Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" |
        Where-Object { $_.CommandLine -like "*$mine*" } |
        ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
    Remove-Item Env:WEBVIEW2_USER_DATA_FOLDER
}
exit $code
