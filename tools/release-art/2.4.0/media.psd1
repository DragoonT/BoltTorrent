# What to photograph for 2.4.0: tools\release-media.ps1 -Version 2.4.0
@{
    # name = the options of tools\gpui-shots.ps1; "WxH|" in front: a window of another size (1200x800 otherwise)
    Stills = @{
        "table"     = "scenario=plain&view=table&theme=light"
        "road"      = "1120x740|mode=air&open=details&pick=ubuntu&theme=dark"
        "settings"  = "scenario=plain&open=settings&section=downloads&theme=light"
        "fixes"     = "1120x740|scenario=troubles&open=fixes&theme=dark&appearance={'text_size':125}"
        "seed"      = "scenario=plain&open=details&pick=sintel&theme=dark"
    }
    # Act, Span, Flags: tools\gpui-film.ps1; Size: the window, 1120x740 otherwise. Pointer: where the drawn pointer goes ("<ms> x,y [click]").
    # Places are in the window's own pixels; Ru where the words move them. Text: a file of words for `type`.
    Films  = @{
        "stats"   = @{
            Act     = "300 stats; 2200 click 464,73; 4400 click 532,73; 6600 click 416,73"
            ActRu   = "300 stats; 2200 click 528,73; 4400 click 606,73; 6600 click 468,73"
            Pointer = "0 640,300; 2200 464,73 click; 4400 532,73 click; 6600 416,73 click"
            PointerRu = "0 680,300; 2200 528,73 click; 4400 606,73 click; 6600 468,73 click"
            Span    = "1100-8200"
            Flags   = "--scenario plain --theme dark"
        }
        "chart"   = @{
            Act     = "1500 click 262,82; 2600 move 280,210; 2900 click 280,210; 3500 move 468,242; 5200 click 262,82; 6300 move 280,274; 6600 click 280,274; 7200 move 468,242"
            Pointer = "0 468,242; 1500 262,82 click; 2900 280,210 click; 3600 468,242; 5200 262,82 click; 6600 280,274 click; 7300 468,242"
            Span    = "700-9600"
            Flags   = "--scenario plain --theme light"
            Text    = 125
        }
        # these two are stills out of a film: they need a click or a few typed words first
        "rocket"  = @{ Size = "1200x800"; Act = "900 click 941,22"; Span = "2000-2100"; Flags = "--scenario plain --theme dark"; Still = $true }
        "palette" = @{ Act = "700 key ctrl-p; 1300 type tray"; ActRu = "700 key ctrl-p; 1300 type {tray}"; Span = "2400-2500"; Flags = "--scenario plain --theme dark"; Still = $true }
        "magnet"  = @{ Act = "900 type magnet:?xt=urn:btih:5a8062c076fa85e8056451c0d9aa04349ae27909&dn=Big+Buck+Bunny; 1300 key enter"; Span = "2400-2500"; Flags = "--scenario plain --theme light --open gate --src none"; Still = $true }
    }
    # "{tray}" above: Windows PowerShell reads this file in the system's own code page, so Cyrillic is spelled in numbers
    Words  = @{ "tray" = 0x0442, 0x0440, 0x0435, 0x0439 }
}
