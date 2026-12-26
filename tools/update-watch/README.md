# What one sees of an update

`watch.py` runs a real BoltTorrent, with torrents that really send, updates it in a sandbox and writes down every change as it
comes: windows (place, size, minimised, gone), processes with their exit codes, the three signs of a handover (`crates/bolttorrent_winint/src/handover.rs`),
what the tracker hears and every block a peer gets. It ends with two numbers: how long there was no window, and how long nothing was sent.

Nothing of it reaches the screen: the programs live on a desktop of their own (`CreateDesktop`), where windows are drawn and can be
photographed all the same. The registry and the shortcuts are the sandbox's, all traffic stays on 127.0.0.1. Two things a start of
BoltTorrent writes for the whole user, the icon of its notifications and the tasks of its button in the taskbar, are put back at the end:
let a run end by itself (one that was killed leaves them until the installed BoltTorrent starts again). The windows of
that desktop never get the keyboard, so whether the focus stays where it was cannot be seen here.

`<out>\timeline.jsonl` has all of it, `<out>\says.txt` what the programs wrote. It takes the two packages that `tools\update-test.ps1` leaves in its `-Work` folder (run that first, `-Reuse` later):

```
py -3.12 tools\update-watch\watch.py button --work <that folder> --out <a folder of its own>
```

| way | what happens |
| --- | --- |
| `button` | one press on "Update", the pill in the title |
| `quit` | quit, and the update goes in on the way out |
| `start` | started with a version waiting |
| `swap` | the handover alone, as `tools\deploy.ps1` asks for it, with the same files |

`--state maximized`, `minimized` or `tray` puts the window there first (a maximized one with `swap` or `start`), `--film` leaves a picture of each window every 50 ms and a sheet of them,
`--torrents 40` makes a longer list. Measure on a quiet computer, and the old and the new version in turns: on a busy one every number doubles.

## On a Mac

`mac.py` lets the test's app, «BoltTorrent Update Test», update itself, and `eyes.swift` writes down every change of what stands on the screen,
as macOS tells it to anybody: which program's windows, where, in which order, who has the keys, whose menus and icons are there. A Mac has no
desktop out of sight, so this one is seen for about twenty seconds and takes the keys (`--behind`: another program has them). `tools\mac-update-test.ps1
-Prepare` makes the two versions, then, on the Mac:

```
python3 -X utf8 tools/update-watch/mac.py --work target/update-test --out /tmp/bolttorrent-watch
```

A and B are the old program and the new one. It is right when there is no moment without a window, B comes to stand over A first and takes the keys and
the menus after that, and A goes last.

## On Linux

`linux.sh` puts one BoltTorrent in the place of another on GNOME, KDE, sway (tiled and floating), labwc and X11, each drawn into memory, takes pictures as
fast as the desktop gives them and says where the window stood before and after, in how many pictures there is none, and when each sign of the
handover came. With `--times 12` it does so twelve times in one session, which has to be alive at the end: GNOME 46 ends when a program ends
whose window has a name for others.

```
tools/linux/wsl.sh 'cargo build --profile local -p bolttorrent-desktop && tools/update-watch/linux.sh --out /tmp/swap'
```

A desktop that tiles may show one or two pictures without a window, KDE 5 puts the new one a pixel off, both are taken for right. The way from the download to
the new version, with two real AppImages, is `tools/linux/update-test.sh`.

## To look at one with your own eyes

`show.py` opens the same kind of BoltTorrent on the screen, with a newer version waiting: press "Update" in its title. It is a program
of its own, with its own list, beside the installed one, which is not touched. Close its window, and nothing of it is left.

```
py -3.12 tools\update-watch\show.py --work <that folder> --lang ru
```

On a Mac too: after `tools\mac-update-test.ps1 -Prepare -Folder Developer/BoltTorrent` run it there, in `~/Developer/BoltTorrent`, with
`--work target/update-test`.
