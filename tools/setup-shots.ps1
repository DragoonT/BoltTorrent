# Pictures of the installer window's screens, taken off screen: the window is created hidden,
# parked outside every monitor and photographed with PrintWindow; nothing shows, nothing takes the
# focus, nothing is installed (the screens show sample data, the computer is not looked at).
#
#   tools\setup-shots.ps1                                  # every screen, ru and en, dark and light
#   tools\setup-shots.ps1 -Only welcome,done -Lang ru -Theme dark
#   tools\setup-shots.ps1 -Exe D:\x\bolttorrent-setup.exe -Out D:\shots
#
# Files: <Out>\<screen>-<lang>-<theme>.png. Call it as `& ...\setup-shots.ps1 -Only a,b` so the
# comma list stays an array.
param(
    [string]$Exe,
    [string]$Out,
    [ValidateSet("ru", "en", "both")][string]$Lang = "both",
    [ValidateSet("dark", "light", "both")][string]$Theme = "both",
    [string[]]$Only
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
if (-not $Exe) { $Exe = Join-Path $root "dist\bolttorrent-setup.exe" }
if (-not $Out) { $Out = Join-Path $root "docs\internal\round12\installer\shots" }
if (-not (Test-Path $Exe)) { throw "no setup at $Exe (tools\make-setup.ps1 builds it)" }
New-Item -ItemType Directory -Force $Out | Out-Null

$screens = @("welcome", "options", "update", "maintenance", "change", "uninstall", "progress",
    "done", "updated", "removed", "running", "newer", "damaged", "error")
if ($Only) { $screens = $Only }
$langs = if ($Lang -eq "both") { @("ru", "en") } else { @($Lang) }
$themes = if ($Theme -eq "both") { @("dark", "light") } else { @($Theme) }

$failed = 0
foreach ($l in $langs) {
    foreach ($t in $themes) {
        foreach ($s in $screens) {
            $png = Join-Path $Out "$s-$l-$t.png"
            $p = Start-Process -FilePath $Exe -WindowStyle Hidden -PassThru -ArgumentList @(
                "--offscreen", "--shot", "`"$png`"", "--screen", $s, "--lang", $l, "--theme", $t)
            if (-not $p.WaitForExit(30000)) {
                # only the process this script started, by its id
                Stop-Process -Id $p.Id -Force
                Write-Warning "$s ($l, $t): no picture within 30 s"
                $failed++
            } elseif ($p.ExitCode -ne 0 -or -not (Test-Path $png)) {
                Write-Warning "$s ($l, $t): exit code $($p.ExitCode)"
                $failed++
            } else {
                Write-Host "saved $png"
            }
        }
    }
}
if ($failed) { exit 1 }
