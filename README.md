<div align="center">

# BoltTorrent

**A Windows torrent client that seeds your own files only through one network adapter.**

Point Air at your VPN adapter: if the adapter goes away, every Air socket closes and nothing leaks out the
normal route. Downloads live in Intake and use your regular internet connection.

![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/engine-Rust%20%C2%B7%20rqbit%209.1-B7410E?logo=rust&logoColor=white)
![Tauri 2](https://img.shields.io/badge/window-Tauri%202%20%C2%B7%20React%2019-24C8DB?logo=tauri&logoColor=white)
![License](https://img.shields.io/badge/license-Apache--2.0-3DA639)

![BoltTorrent, the Air tab: upload over the last 30 minutes, the list of seeds and the journal](docs/screenshots/v2/air.png)

</div>

## Why

Most clients let you *prefer* an interface. For your own releases BoltTorrent binds every socket to it:
trackers, peers, DNS, DHT and uTP all leave from the adapter's own address, with `IP_UNICAST_IF` set, so
Windows has no other route to pick. When the adapter disappears or changes its address, seeding stops
within a second and comes back on its own when the adapter does.

It keeps two jobs apart, each in its own rqbit session:

| Tab | What it is for | Network | What it never does |
| --- | --- | --- | --- |
| **Air** | Seeding your own files, for example a release you published on a private tracker | Only the adapter, with a kill switch. DHT and uTP off by default | Write to those files. Storage is opened read-only and downloading is switched off per torrent |
| **Intake** | Ordinary downloads: `.torrent`, magnet or http link, file selection, a queue, then seeding up to a ratio limit (2.0× by default) | Your regular internet connection, with DHT, peer exchange, UPnP port forwarding and LSD on. Keeps going when the adapter is gone | Touch Air's files. A download that would land on them is refused |

## Features

**From rqbit**

- Watch video or listen to audio while it downloads: needed pieces come first, seeking works, and there is
  an `.m3u8` playlist for VLC and similar players
- Full peer table (address, client, TCP or uTP, progress, speeds, totals) and adding peers by hand
- Session stats, a live engine log with level filter and search, download and upload limits
- DHT, peer exchange, uTP; for Intake also UPnP port forwarding and local peer discovery (LSD). Air keeps
  DHT and uTP off by default and binds them to the adapter when on
- Add by http(s) link, pick files by mask (`*.mkv`, `episode 0?` or `/regex/`)
- Save the `.torrent` of any item, create a `.torrent` from a file or folder (with the private flag)
- A watch folder: a new `.torrent` there goes to Intake by itself and is renamed to `.added`
- A local HTTP API with Prometheus metrics, on `127.0.0.1` only and off by default

**What BoltTorrent adds on top**

- A 30-minute graph per tab with event marks; on Air's, the time without the adapter is hatched out. Drag across it
  to see how much moved in that span and which items moved it; they light up in the list
- Copies-given-away cells for Air, ratio progress for Intake, a 16-week upload heatmap
- Quiet mode: one switch caps upload so games and calls keep the network
- After the queue finishes: do nothing, sleep or shut down, with a minute to cancel
- Rows or a dense sortable table, filters, multi-select with bulk pause, resume, check and remove
- Keyboard first: every action has a key, the graph and the heatmap included

**Left out**: the DLNA media server, mDNS and SOCKS. Air never uses LSD or UPnP: that traffic would not go
through the adapter.

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/v2/intake-details.png" alt="Intake with a download's details open: piece map, numbers and ratio limit"></td>
    <td width="50%"><img src="docs/screenshots/v2/air-brush.png" alt="A span selected on the Air graph, with who sent the most in it"></td>
  </tr>
  <tr>
    <td align="center"><sub>Intake, a download's details</sub></td>
    <td align="center"><sub>A span selected on the graph</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/v2/intake-table.png" alt="Intake as a dense table with sortable columns"></td>
    <td><img src="docs/screenshots/v2/air-gate.png" alt="The window before adding a torrent to Air: the folder check"></td>
  </tr>
  <tr>
    <td align="center"><sub>Table view</sub></td>
    <td align="center"><sub>Before adding: BoltTorrent checks your files</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/v2/air-lost.png" alt="The adapter is gone: Air stopped, the time without it hatched on the graph"></td>
    <td><img src="docs/screenshots/v2/air-light.png" alt="The Air tab in the light theme"></td>
  </tr>
  <tr>
    <td align="center"><sub>No adapter: Air stops, downloads go on</sub></td>
    <td align="center"><sub>Light theme</sub></td>
  </tr>
</table>

## Quick start

1. Build it (see [Build](#build)) or take `bolttorrent.exe` from `dist\`. It is a single file with no
   installer; WebView2 ships with Windows 11.
2. Run it once. It writes `%APPDATA%\bolttorrent\config.toml` with comments.
3. Set `interface` to your adapter's name and restart: Air seeds only through it. Names are listed by
   `Get-NetAdapter | Format-Table Name, Status`. Intake needs nothing set up.
4. If Windows asks about the firewall, allow it: Air listens on the adapter's address and Intake on its own
   port, and incoming connections need the rule.
5. Drop a `.torrent` on the window, or paste a magnet or http link with Ctrl+V.

The interface is in English. Russian is one switch away in **Settings → General → Language**.

## Adding a torrent

Drop a `.torrent`, press **Seed files** / **Add** (Ctrl+O) or paste a link. The window that opens asks three
things:

1. **What to do**: download to Intake, or seed your own files on Air.
2. **Network**: for Air, a reminder that it goes only through the adapter; for Intake, that it uses your
   regular connection.
3. **Files**. For Air, the folder with the source files (the release folder or the one it sits in); BoltTorrent
   shows at once whether every file is there and has the right size. For Intake, the download folder, free
   space, checkboxes per file, the ratio limit and *Start now*.

Seeding to a private tracker: download the `.torrent` **from your own topic's page** after you publish. That
copy carries your personal key. BoltTorrent verifies the pieces and reports a complete source (`left=0`) to the
tracker. Personal keys never show up in the window or the log.

A magnet or http link is resolved in the session of the tab it goes to. For Intake that is the regular
network, with the trackers in the link (`tr=`) and DHT. For Air it is the adapter: without the adapter an Air
link cannot be opened.

## Configuration

`%APPDATA%\bolttorrent\config.toml`, or your own file with `bolttorrent.exe --config D:\bolttorrent\config.toml`:

```toml
# Air: everything here goes through the adapter
interface = "TorrentVPN"   # the adapter's name from Network Connections
listen_port = 0            # Air's incoming port on the adapter's address; 0 picks a free one
# announce_port = 50122    # if the port is seen outside under another number
dns = ["1.1.1.1"]          # DNS for tracker names ("address" or "address:port"), queried through the adapter

# Intake: the regular network
intake_listen_port = 0     # Intake's incoming port; 0 picks a free one, UPnP asks the router to open it

quiet_upload_kib = 256     # upload cap in Quiet mode, KiB/s
# peer_id_prefix = "-qB4650-"   # exactly 8 characters, if a tracker rejects rqbit's id
# data_dir = "D:\\bolttorrent"     # where the list and history live
```

Theme, download folder, speed limits, the network switches of each tab (DHT and uTP for Air; DHT, uTP, UPnP
and LSD for Intake), the watch folder, the local API and log detail are set in the window (Ctrl+,). Windows reserves port ranges for Hyper-V and WSL; if the port you set is one of them,
BoltTorrent takes a random one and says so in the journal.

## What is guaranteed

For **Air**, every byte goes through the adapter:

| What | How |
| --- | --- |
| Outgoing sockets (trackers, peers, DNS) | Bound to the adapter: its IP as the source address plus `IP_UNICAST_IF`, so no other interface can carry them |
| Incoming connections | Listened for on the adapter's address only, never `0.0.0.0` |
| Tracker names | Resolved by BoltTorrent's own DNS client through the adapter; the system resolver is not used |
| Magnet and http links | Only inside Air's live session: trackers, DHT and the http fetch all go through the adapter and its DNS |
| DHT and uTP | Off by default; when on, bound to the adapter. LSD and UPnP are never used. Private torrents get no DHT and no peer exchange |
| Adapter lost or its IP changed | Checked every second. Air's session stops, its port closes, no announces; it restarts by itself when the adapter is back |
| Air files | Read-only storage and no downloading for every Air torrent. A hash mismatch is an error, and nothing is reported to the tracker |

**Intake** runs in a separate session on Windows' normal routing and DNS, so the adapter coming and going
never stops a download. And for both:

| What | How |
| --- | --- |
| Intake files | Written only to the chosen download folder. Deleting a download with its files never touches Air's files |
| Player and API | A server on `127.0.0.1` only: random token in the player's paths, the API is opt-in and checks `Host` |
| Restart | BoltTorrent, not rqbit, restores the list: nothing starts before it has its tab, storage and place in the queue |

## Keyboard

| Keys | Action |
| --- | --- |
| Ctrl+1 / Ctrl+2 | Air / Intake |
| Ctrl+O, Ctrl+V | Add a torrent, paste a link |
| ↑ ↓, Enter | Move in the list, open details |
| Space, Del | Pause or resume, remove |
| Ctrl+click, Shift+click, Ctrl+A | Select several |
| Alt+↑ ↓ | Move in the queue |
| Ctrl+F, Ctrl+L, Ctrl+, | Search, log, settings |
| ← → on the graph, Shift to select | Move in time, select a span |

## Local HTTP API

Off by default. Turn it on in **Settings → Access**; it listens on `127.0.0.1` (port 3030 unless you change
it) and keeps rqbit's paths:

```text
GET  /torrents                         GET  /stats
GET  /torrents/{hash}                  GET  /metrics            (Prometheus)
GET  /torrents/{hash}/stream/{file}    Range supported, for players and seeking
GET  /torrents/{hash}/playlist         GET  /torrents/playlist
POST /torrents                         body: magnet, http link or path to a .torrent; goes to Intake
POST /torrents/{hash}/pause|start|forget|delete
```

Requests with a foreign `Host` header, or sent by a web page (`Origin`, `Sec-Fetch-Site`), are refused.

## Build

You need Rust (MSVC toolchain), Visual Studio 2022 Build Tools with the Windows SDK, CMake on `PATH`, and
Node.js.

```powershell
cd ui; npm install; npm run build; cd ..     # the window's page, embedded into the exe
cargo build --release -p bolttorrent-app        # bolttorrent.exe
cargo build --release -p bolttorrent            # the classic GPUI window, bolttorrent-classic.exe
```

`tools\deploy.ps1` does all three, replaces the build in `dist\` and restarts BoltTorrent: a copy started
from `dist\` is closed the way its own Close button does it (the list is saved), and the new build opens.
The previous `.exe` files move to `dist\old\<time>\`. `-NoRestart` leaves a running copy alone. If the
linker fails with `LNK1104` (the path to `target` is too long), use a short one:
`$env:CARGO_TARGET_DIR = "C:\sb-target"`.

## Tests and checks

None of these open a window on screen.

```powershell
cargo test -p librqbit-dualstack-sockets   # binding to the adapter
cargo test -p bolttorrent-core                # engine: Air on the adapter, Intake apart, queue, ratio limit, kill switch, DNS, port
cargo test -p bolttorrent-app                 # the window's shell and local server
cargo test --workspace                     # everything, rqbit's tests included
```

- **The window without the engine**: `cd ui; npm run dev`, then <http://localhost:3031>. A demo engine
  with believable data stands in. The address picks the view: `#mode=intake`, `#scenario=lost|empty`,
  `#theme=light`, `#lang=ru`, `#open=gate|details|settings|logs|create`, `#brush=10-6`. Ctrl+Shift+L drops
  and restores the adapter.
- **Screenshots of every view**: `tools\ui-shots.ps1` (headless Edge; needs `npx vite preview` in `ui`).
  `-Lang ru` takes them in Russian.
- **The real window with the real engine, off screen and without focus**: `tools\app-check.ps1 -Exe
  target\debug\bolttorrent.exe -Config <config.toml with its own data_dir> -Steps steps.json -Out <folder>`
  runs steps inside the page through WebView2's debugging port and takes screenshots.
- **On a real adapter** (traffic stays on this computer):

  ```powershell
  $env:BOLTTORRENT_REAL_ADAPTER = "TorrentVPN"
  cargo test -p bolttorrent-core --test seed real_adapter -- --ignored --nocapture
  ```

## Layout

| Path | What lives there |
| --- | --- |
| `crates/librqbit` and its neighbours | rqbit 9.1.0 with BoltTorrent's changes (listed in `NOTICE`) |
| `crates/dualstack_sockets` | Binding sockets to the adapter on Windows |
| `crates/bolttorrent_core` | The engine: Air's adapter-bound session with the kill switch, Intake's session, queue, history, journal, `seeds.json` |
| `crates/bolttorrent_app` | The window's Tauri 2 shell: commands, the local server, the watch folder, *when done* |
| `ui/` | The window's page (React 19, Vite, Tailwind 4, zustand) and the demo engine |
| `crates/bolttorrent` | The classic GPUI window, `bolttorrent-classic.exe` |

Development notes, what was checked and what was not: [docs/STATUS.md](docs/STATUS.md) (in Russian).

## Credits and license

BoltTorrent is built on [rqbit](https://github.com/ikatson/rqbit) by Igor Katson: the BitTorrent engine and the
starting point of the window's React client. Changes to rqbit are listed in [NOTICE](NOTICE).

Apache-2.0, like rqbit. See [LICENSE](LICENSE).
