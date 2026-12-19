# The pictures and short films of one release, off screen, in both languages, into docs\media\releases\<version>\<lang>.
# Every version has its own: tools\release-art\<version>\media.psd1 says what to photograph in the demo window,
# cards.html beside it lays that out (its cover is drawn for this version alone). docs\RELEASING.md has the whole story.
#
#   tools\release-media.ps1 -Version 2.4.0                      # everything
#   tools\release-media.ps1 -Version 2.4.0 -Lang ru -Only cover,stats
#   tools\release-media.ps1 -Version 2.4.0 -Reuse               # draw the cards again from the shots already in -Work
#
# Pictures of the Mac's window are taken there (tools/mac/shots.sh, <version>/mac-views) and put into -Work\<lang> first.
# Needs Python 3.12 with Pillow and numpy, ffmpeg on PATH, Edge; for trophies also rlottie-python.
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [string]$Exe,   # dist\bolttorrent.exe
    [string[]]$Lang = @("en", "ru"),
    [string[]]$Only = @(),
    [string]$Work,
    [switch]$Reuse
)
$ErrorActionPreference = "Stop"
# powershell.exe -File hands "en,ru" over as one word
$Lang = @($Lang | ForEach-Object { $_ -split "," })
$Only = @($Only | ForEach-Object { $_ -split "," })
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
if (-not $Exe) { $Exe = Join-Path $root "dist\bolttorrent.exe" }
$art = Join-Path $PSScriptRoot "release-art\$Version"
if (-not (Test-Path "$art\cards.html")) { throw "no tools\release-art\$Version\cards.html: this version has no pictures yet (docs\RELEASING.md)" }
if (-not $Work) { $Work = Join-Path $env:TEMP "bolttorrent-release-$Version" }
$media = Import-PowerShellDataFile "$art\media.psd1"
$utf8 = New-Object Text.UTF8Encoding $false

# A profile of its own, so nobody's settings show in the pictures (as in tools\readme-media.ps1).
$clean = Join-Path $Work "profile"
New-Item -ItemType Directory -Force (Join-Path $clean "bolttorrent") | Out-Null
[IO.File]::WriteAllText((Join-Path $clean "bolttorrent\window.json"),
    '{"appearance":{"tablo_dark":"night","tablo_light":"paper","classic_dark":"classic-dark","classic_light":"classic-light"}}')
$appData = $env:APPDATA
$env:APPDATA = $clean
try {
    foreach ($l in $Lang) {
        $dir = Join-Path $Work $l
        New-Item -ItemType Directory -Force $dir | Out-Null
        if (-not $Reuse) {
            if (-not (Test-Path $Exe)) { throw "$Exe not found: build it with cargo build --release -p bolttorrent-desktop" }
            $program = (Resolve-Path $Exe).Path
            $sizes = @{}
            foreach ($n in $media.Stills.Keys) {
                $size, $view = if ($media.Stills[$n] -match '^(\d+x\d+)\|(.*)$') { $Matches[1], $Matches[2] } else { "1200x800", $media.Stills[$n] }
                if (-not $sizes[$size]) { $sizes[$size] = [ordered]@{} }
                $sizes[$size][$n] = $view
            }
            foreach ($s in $sizes.Keys) {
                $w, $h = $s -split "x"
                & "$PSScriptRoot\gpui-shots.ps1" -Exe $program -Out $dir -Lang $l -Width $w -Height $h -Extra $sizes[$s] -Only @($sizes[$s].Keys)
            }
        }
        $films = @{}
        foreach ($n in $media.Films.Keys) {
            $f = $media.Films[$n]
            $ru = $l -eq "ru"
            $act = if ($ru -and $f.ActRu) { $f.ActRu } else { $f.Act }
            foreach ($word in $media.Words.Keys) { $act = $act.Replace("{$word}", (-join [char[]]$media.Words[$word])) }
            $films[$n] = @{ pointer = [string]$(if ($ru -and $f.PointerRu) { $f.PointerRu } else { $f.Pointer }) }
            if ($f.Ring) { $films[$n].ring = $f.Ring }
            if ($f.Cut) { $films[$n].cut = $f.Cut }
            if ($Reuse) { continue }
            $flags = $f.Flags
            $fw, $fh = $(if ($f.Size) { $f.Size } else { "1120x740" }) -split "x"
            if ($f.Text) {
                $look = Join-Path $Work "text-$($f.Text).json"
                [IO.File]::WriteAllText($look, "{`"text_size`":$($f.Text)}", $utf8)
                $flags += " --appearance `"$look`""
            }
            & "$PSScriptRoot\gpui-film.ps1" -Exe $program -Out "$dir\films" -Name $n -Lang $l -Width $fw -Height $fh -Span $f.Span -Sheet 8 -Act $act -Flags $flags
            if ($f.Still) {
                $last = Get-ChildItem "$dir\films\$n" -Filter "f*.png" | Sort-Object { [int]$_.BaseName.Substring(1) } | Select-Object -Last 1
                Copy-Item $last.FullName "$dir\$n.png"
            }
        }
        [IO.File]::WriteAllText("$dir\films.json", ($films | ConvertTo-Json -Depth 4), $utf8)
        & py -3.12 -I -X utf8 "$PSScriptRoot\release-art\render.py" $Version --lang $l --work $dir --out "$root\docs\media\releases\$Version\$l" "--only=$($Only -join ",")"
        if ($LASTEXITCODE) { throw "render.py failed" }
    }
} finally { $env:APPDATA = $appData }
