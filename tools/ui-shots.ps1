# Screenshots of the BoltTorrent 2 window on the demo engine, taken by headless Edge: no window is
# shown and focus is not taken. Needs the built UI served on http://localhost:3031
# (cd ui; npx vite preview) — or pass -Url.
#
#   tools\ui-shots.ps1                    # all views into docs\screenshots\v2
#   tools\ui-shots.ps1 -Only air,gate     # some of them
#   tools\ui-shots.ps1 -Lang ru -Out docs\screenshots\v2-ru   # the Russian interface
param(
    [string]$Url = "http://localhost:3031/",
    [string]$Out = (Join-Path $PSScriptRoot "..\docs\screenshots\v2"),
    [string[]]$Only = @(),
    [int]$Width = 1200,
    [int]$Height = 820,
    [ValidateSet("en", "ru")][string]$Lang = "en"
)
$ErrorActionPreference = "Stop"

$views = [ordered]@{
    "air"            = "mode=air"
    "air-brush"      = "brush=10-6"
    "air-details"    = "open=details&pick=blender"
    "air-files"      = "open=details&pick=blender&tab=2"
    "air-trackers"   = "open=details&pick=mit&tab=4"
    "air-gate"       = "open=gate"
    "air-lost"       = "scenario=lost"
    "air-light"      = "theme=light"
    "air-empty"      = "scenario=empty"
    "intake"         = "mode=intake"
    "intake-brush"   = "mode=intake&brush=12-7"
    "intake-details" = "mode=intake&open=details&pick=arch"
    "intake-files"   = "mode=intake&open=details&pick=kdenlive&tab=2"
    "intake-gate"    = "mode=intake&open=gate"
    "intake-source"  = "mode=intake&open=gate&src=none"
    "intake-remove"  = "mode=intake&open=remove&pick=sintel"
    "intake-light"   = "mode=intake&theme=light"
    "intake-empty"   = "mode=intake&scenario=empty"
    "settings"       = "open=settings"
    "settings-speed" = "open=settings&section=speed"
    "settings-net"   = "open=settings&section=network"
    "settings-access"= "open=settings&section=access"
    "air-table"      = "mode=air&view=table"
    "intake-table"   = "mode=intake&view=table"
    "intake-bulk"    = "mode=intake&bulk=3"
    "intake-peers"   = "mode=intake&open=details&pick=arch&tab=3"
    "logs"           = "open=logs"
    "create"         = "open=create"
    "player"         = "mode=intake&open=player&pick=sintel"
    "addpeers"       = "mode=intake&open=addpeers&pick=arch"
    "intake-options" = "mode=intake&open=details&pick=arch&tab=5"
    "air-options"    = "open=details&pick=blender&tab=5"
    "intake-trackers"= "mode=intake&open=details&pick=arch&tab=4"
    "rss"            = "mode=intake&open=rss"
    "air-unreachable"= "reach=none"
    "search"         = "mode=intake&open=search&q=amd64"
}

$edge = @(
    "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe",
    "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $edge) { throw "msedge.exe not found" }

New-Item -ItemType Directory -Force $Out | Out-Null
$profile = Join-Path $env:TEMP "bolttorrent-ui-shots"
$failed = @()
foreach ($name in $views.Keys) {
    if ($Only.Count -and $Only -notcontains $name) { continue }
    $png = Join-Path (Resolve-Path $Out) "$name.png"
    if (Test-Path $png) { Remove-Item $png }
    $target = $Url + "#" + $views[$name] + "&lang=$Lang"
    $args = @(
        "--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
        "--user-data-dir=$profile", "--force-device-scale-factor=1",
        "--window-size=$Width,$Height", "--virtual-time-budget=4000",
        "--screenshot=$png", $target
    )
    $p = Start-Process -FilePath $edge -ArgumentList $args -WindowStyle Hidden -PassThru -Wait
    if (Test-Path $png) { Write-Host "ok   $name" } else { Write-Host "FAIL $name"; $failed += $name }
}
if ($failed.Count) { throw "shots failed: $($failed -join ', ')" }
