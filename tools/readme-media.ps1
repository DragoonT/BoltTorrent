# Renders every picture and animation of README.md and README.ru.md into docs\media, off screen,
# from the demo engine (`bolttorrent.exe --demo`): stills through tools\gpui-shots.ps1, films
# through tools\gpui-film.ps1 (nothing appears on screen or takes focus), then
# tools\readme_media.py lays them on calm cards and encodes GIF, WebP and MP4 with ffmpeg.
#
#   tools\readme-media.ps1                         # everything, from dist\bolttorrent.exe
#   tools\readme-media.ps1 -Only stills,looks      # parts: stills, looks, hero, story, social
#   tools\readme-media.ps1 -Exe C:\sb-target\release\bolttorrent.exe
#   tools\readme-media.ps1 -Lang ru -Out docs\media\ru
#
# Needs: Python 3.12 with Pillow (py -3.12), ffmpeg on PATH. Takes about three minutes.
# Each picture is in a dark and a light version; README serves them with <picture> and
# prefers-color-scheme. A contact sheet of everything made is left in -Work for a look.
param(
    [string]$Exe = (Join-Path $PSScriptRoot "..\dist\bolttorrent.exe"),
    [string]$Out = (Join-Path $PSScriptRoot "..\docs\media"),
    [string[]]$Only = @(),
    [ValidateSet("en", "ru")][string]$Lang = "en",
    [string]$Work = (Join-Path $env:TEMP "bolttorrent-readme-media"),
    # Keep the window pictures already in -Work (for a rerun of looks, story or social only).
    [switch]$Reuse
)
$ErrorActionPreference = "Stop"
if (-not (Test-Path $Exe)) { throw "$Exe not found: build it with cargo build --release -p bolttorrent-desktop" }
if (-not (Get-Command ffmpeg -ErrorAction SilentlyContinue)) { throw "ffmpeg is not on PATH" }
$Exe = (Resolve-Path $Exe).Path
New-Item -ItemType Directory -Force $Out, $Work | Out-Null
$Out = (Resolve-Path $Out).Path
$Work = (Resolve-Path $Work).Path
$py = Join-Path $PSScriptRoot "readme_media.py"
$themes = @("dark", "light")
function Test-Part([string]$part) { -not $Only.Count -or $Only -contains $part }
function Invoke-Py { & py -3.12 -I $py @args; if ($LASTEXITCODE) { throw "readme_media.py $($args[0]) failed" } }

# ---- stills: the views of README's sections, each in both themes (gpui-shots -Extra views)
$stills = [ordered]@{
    "air"        = "mode=air"                                      # Tablo, seeding on Air
    "intake"     = "mode=intake&pick=arch"                         # Tablo, downloads and a panel
    "details"    = "mode=intake&open=details&pick=kdenlive&tab=2"  # a download's files
    "killswitch" = "scenario=lost"                                 # the adapter is gone
    "classic"    = "look=classic&mode=intake&pick=arch"            # Classic
    "stats"      = "open=stats"
    "awards"     = "open=achievements"
    "search"     = "mode=intake&open=search&q=ubuntu"
    "rss"        = "mode=intake&open=rss"
    "settings"   = "open=settings&section=network"
    "appearance" = "open=settings&section=appearance"
    "gate"       = "mode=intake&open=gate"                         # adding a torrent
}
$stillDir = Join-Path $Work "stills"
$needStills = (Test-Part "stills") -or (Test-Part "looks") -or (Test-Part "story") -or (Test-Part "social")
if ($needStills) {
    $extra = [ordered]@{}
    foreach ($name in $stills.Keys) {
        foreach ($t in $themes) {
            $view = "readme-$name-$t"
            if ($Reuse -and (Test-Path (Join-Path $stillDir "$view.png"))) { continue }
            $extra[$view] = "$($stills[$name])&theme=$t"
        }
    }
    if ($extra.Count) {
        & (Join-Path $PSScriptRoot "gpui-shots.ps1") -Exe $Exe -Out $stillDir -Lang $Lang `
            -Width 1200 -Height 800 -Extra $extra -Only @($extra.Keys)
    }
}
function Get-Still([string]$name, [string]$theme) { Join-Path $stillDir "readme-$name-$theme.png" }

if (Test-Part "stills") {
    foreach ($name in $stills.Keys) {
        if ($name -eq "gate" -or $name -eq "intake") { continue }   # only inside the storyboard and looks
        foreach ($t in $themes) { Invoke-Py still (Get-Still $name $t) (Join-Path $Out "$name-$t.png") }
    }
}

# ---- the two looks on one card
if (Test-Part "looks") {
    foreach ($t in $themes) {
        Invoke-Py looks (Get-Still "intake" $t) (Get-Still "classic" $t) (Join-Path $Out "looks-$t.png") --theme $t
    }
}

# ---- hero: the main flow, calm (Air, then Intake, a download's details, Statistics)
if (Test-Part "hero") {
    $filmDir = Join-Path $Work "film"
    foreach ($t in $themes) {
        & (Join-Path $PSScriptRoot "gpui-film.ps1") -Exe $Exe -Out $filmDir -Name "hero-$t" -Lang $Lang `
            -Width 1120 -Height 740 -Span "500-11500" -Sheet 12 `
            -Act "2800 intake; 5400 open details; 8400 stats" -Flags "--theme $t --pick arch"
        Invoke-Py film (Join-Path $filmDir "hero-$t") (Join-Path $Out "hero-$t") --theme $t
    }
}

# ---- storyboard: add -> download -> seed, looping
if (Test-Part "story") {
    foreach ($t in $themes) {
        Invoke-Py story (Join-Path $Out "story-$t") (Get-Still "gate" $t) (Get-Still "intake" $t) (Get-Still "air" $t) --theme $t
    }
}

# ---- GitHub's social preview (Settings -> General -> Social preview; uploaded by hand)
if (Test-Part "social") {
    Invoke-Py social (Get-Still "air" "dark") (Join-Path $Out "social-preview.png")
}

# ---- a contact sheet of everything in -Out, to look at before committing
$made = Get-ChildItem $Out -File | Where-Object { $_.Extension -in ".png", ".gif" } | Sort-Object Name
if ($made) {
    Invoke-Py sheet (Join-Path $Work "check.png") @($made.FullName)
    $mb = (Get-ChildItem $Out -File | Measure-Object Length -Sum).Sum / 1MB
    Write-Host ("docs\media: {0} files, {1:N1} MB; contact sheet: {2}" -f (Get-ChildItem $Out -File).Count, $mb, (Join-Path $Work "check.png"))
}
