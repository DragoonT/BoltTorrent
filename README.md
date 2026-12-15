<div align="center">

# BoltTorrent

**A Windows torrent client that seeds your own files only through one network adapter.**

Point Air at your VPN adapter: if the adapter goes away, every Air socket closes and nothing leaks out the
normal route. Downloads live in Intake and use your regular internet connection.

![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/engine-Rust%20%C2%B7%20rqbit%209.1-B7410E?logo=rust&logoColor=white)
![GPUI](https://img.shields.io/badge/window-Rust%20%C2%B7%20GPUI%20Kit-24C8DB?logo=rust&logoColor=white)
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
| **Intake** | Ordinary downloads: `.torrent`, magnet or http link, file selection, a queue, then seeding up to a ratio limit (2.0× by default) | Your regular internet connection, with DHT, peer exchange, UPnP / NAT-PMP port forwarding and LSD on; I2P if you turn it on. Keeps going when the adapter is gone | Touch Air's files. A download that would land on them is refused |

## Features

**Downloading and seeding**

- Watch video or listen to audio while it downloads: needed pieces come first, seeking works, and there is
  an `.m3u8` playlist for VLC and similar players
- Per file: skip, normal or high priority (high files download first); pick files by mask (`*.mkv`,
  `episode 0?` or `/regex/`)
- Per torrent: upload, download and peer limits, force start past the queue, its own name in the list, a
  category and tags, its trackers (add, remove, announce now), moving its files to another folder, the magnet
  link, and super seeding (BEP 16) for a new release with few seeds
- Per torrent: a seeding limit by ratio, by time or by time without upload — each the general one, none or its
  own — and what happens then: stop, remove, remove with files or super seeding (Air: stop or super seeding)
- Per download: sequential order or first and last pieces first; rename its files and folders
- Queues for downloads and for seeding, a cap on all active torrents together, slow torrents left out of the
  queue, a global peer cap, a folder that finished downloads move to, categories with their own folders
- Automatic torrent management: a download's folder follows its category and moves with it
- Content layout (original, subfolder, no subfolder), excluded file names by mask and files without an
  extension, a check again on completion, copies of `.torrent` files on add and on completion
- Add options as in qBittorrent: add stopped, a stop condition, top of the queue, skip the hash check, merge
  trackers of a torrent already in the list, add without the dialog
- Reserve disk space for whole files, keep unfinished downloads in a folder of their own, `.!qB` on files still
  downloading; "Remove with files" can send them to the Recycle Bin
- BitTorrent v2 and hybrid torrents (BEP 52): `.torrent` files and `btmh` magnet links, merkle piece checks,
  piece layers fetched from peers, both swarms of a hybrid torrent
- Rate limits for uTP, LAN peers and protocol overhead switchable; upload slots (all and per torrent); a cap on
  requests per peer
- Protocol encryption (MSE/PE: prefer, require, allow or off, per tab), DHT, peer exchange, uTP and web seeds
  (BEP 19). For Intake also UPnP / NAT-PMP port forwarding and local peer discovery (LSD)
- For Intake: trackers added to new downloads (a list, and a list by URL refreshed every 6 hours; not for
  private torrents), an anonymous mode (no client name, no peer id prefix, no LSD) and an embedded HTTP tracker
  (off by default, with port forwarding)
- Tracker settings from qBittorrent's Advanced page: tiers, announce IP and port, concurrent HTTP announces,
  stop timeout, reannounce on address change, HTTPS certificate check
- Magnet links with `so=`, `ws=` and `x.pe=`; BEP 17 HTTP seeds; WebTorrent trackers are skipped
- I2P for Intake through a SAM v3 bridge (i2pd or Java I2P): I2P trackers and peers, mixed mode, I2P peer
  exchange, tunnel settings, a persistent `.b32.i2p` address. Air never uses I2P
- An IP blocklist (a URL or a file, P2P/eMule format), banning a peer from the peer table or an IP, a CIDR block
  or a range (IPv4 and IPv6), a SOCKS5 proxy for Intake (with it set, nothing of Intake goes around it)
- Full peer table (address, client, TCP or uTP, encrypted or not, progress, speeds, totals) and adding peers
  by hand; session stats; a live engine log with level filter and search
- The peer table also shows qBittorrent's flags (with a legend), relevance, the files a peer has, our
  contribution and, when switched on, the peer's country (DB-IP Lite, downloaded monthly over Intake's
  network) and Intake peers' host names (reverse DNS, never for Air); "Copy IP:port" in its menu. Per torrent:
  availability (distributed copies) with a pieces availability bar, HTTP sources (web seeds, a magnet's
  `ws=` and BEP 17 HTTP seeds in one list) to add, edit and remove for Intake. A Statistics dialog (all-time traffic and ratio, waste, disk queue, request latency,
  announces waiting) opens from the status bar. "Display seconds in ETA" in General settings
- Add by `.torrent`, magnet or http(s) link; save the `.torrent` of any item; create a `.torrent` from a file
  or folder with qBittorrent's options: v1, v2 or hybrid, piece size, trackers in tiers, web seeds, source,
  private, ignore dot files, align files to pieces (v1), cancel while hashing

**Finding and automating**

- Search across your Torznab indexers (Jackett, Prowlarr) and download a result in one click
- Search plugins in qBittorrent's format (Python 3.9+, not installed by BoltTorrent): install from a file or a
  link, enable/disable, update from the official index; results stream into the same table as Torznab
- Search tabs with filters (names only, seeds, size), history, kept between restarts; middle-click closes
- RSS and Atom feeds: feed folders and order, read marks, article links and torrent links in the article text,
  back-off for failing feeds, articles per feed
- RSS rules as in qBittorrent: wildcards or regular expressions, episode filter, smart episode filter, ignore
  matches for N days, tags and content layout, category and folder, clone, and import/export in qBittorrent's
  format
- Alternative speed limits on a schedule (every day, weekdays, weekends); several watch folders, each with its
  own folder, category, layout and paused state, and a choice of what happens to the `.torrent`
- Notifications as in qBittorrent: a master switch, torrent added, download finished, torrent and tracker errors
- Run a program when a torrent is added or finishes, with all of qBittorrent's parameters
  (`%N %L %G %F %R %D %C %Z %T %I %J %K`, `%F` is the content path, `%D` the save folder); a console window if
  you want one. When a download finishes, optionally sleep or shut down with a minute to cancel
- E-mail when a download finishes: several recipients, STARTTLS or SSL/TLS, login with the password kept
  encrypted by Windows (DPAPI), a test e-mail
- Web UI and WebAPI v2 compatible with qBittorrent 5.3.1: VueTorrent, Sonarr, Radarr, Prowlarr and phone apps
  connect to BoltTorrent as to qBittorrent; a built-in page of its own; HTTPS, login, ban after failed logins,
  CSRF and `Host` checks, DynDNS. Off by default: **Settings → Access**
- Tray icon, start with Windows, `.torrent` and magnet links opened by BoltTorrent (per user, switchable back)
- A local HTTP API with Prometheus metrics, on `127.0.0.1` only and off by default

**Window and behaviour**

- Filter by tracker (no tracker, tracker error, other error, warning, each site); search by info hash; in
  Classic, start, stop or remove everything in a filter from its menu
- A "Copy" submenu (name, info hash v1 and v2, magnet link, comment, content path), "Copy path" on the Files
  tab, invert selection, a second sort column and "Open destination folder" (Classic)
- Pause the whole session and resume exactly what ran; start the session paused; a time limit on waiting at exit
- Lock the window with a password (Ctrl+Alt+L, kept as a PBKDF2 hash); ask before removing, exiting and
  rechecking; speed in the window title; keep the PC awake while seeding
- Mark-of-the-Web on Intake's downloaded files (on by default)
- A log file with rotation and removal of old copies; a Peers tab in the log with refused addresses
- An Advanced page: peer timeouts, DHT bootstrap nodes, window refresh interval

**What only BoltTorrent has**

- Air: your own releases seeded read-only through one adapter, with a kill switch
- A 30-minute graph per tab with event marks; on Air's, the time without the adapter is hatched out. Drag across it
  to see how much moved in that span and which items moved it; they light up in the list
- Copies-given-away cells for Air, ratio progress for Intake, a 16-week upload heatmap
- Quiet mode: one switch caps upload so games and calls keep the network; it can have its own upload and
  download limits
- Rows or a dense sortable table, filters by state and category, multi-select with bulk actions
- Keyboard first: every action has a key, the graph and the heatmap included
- English and Russian

**Left out**: the DLNA media server and mDNS; WebTorrent (WebRTC); the whole fast extension (BEP 6); I2P DHT and
UDP trackers over I2P; read cache statistics (rqbit has no read cache); outgoing connections per second. Air
never uses LSD, UPnP, NAT-PMP, I2P, the proxy or web seeds: that traffic would not go through the adapter.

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
  <tr>
    <td><img src="docs/screenshots/v2/search.png" alt="Search across Torznab indexers with results sorted by seeders"></td>
    <td><img src="docs/screenshots/v2/rss.png" alt="RSS feeds with their items and auto-download rules"></td>
  </tr>
  <tr>
    <td align="center"><sub>Search through your indexers</sub></td>
    <td align="center"><sub>RSS with auto-download rules</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/v2/intake-options.png" alt="A download's own options: name, category, tags, limits, seeding, queue, folder"></td>
    <td><img src="docs/screenshots/v2/settings-net.png" alt="Network settings: Air through the adapter, Intake on the regular internet, encryption per tab"></td>
  </tr>
  <tr>
    <td align="center"><sub>Options of one torrent</sub></td>
    <td align="center"><sub>Network per tab</sub></td>
  </tr>
</table>

## Quick start

1. Build it (see [Build](#build)) and install it with `tools\deploy.ps1`, which puts it in
   `%LOCALAPPDATA%\Programs\BoltTorrent` with a Start menu shortcut and an entry in Settings > Apps (no
   administrator rights). It is a single native executable with no browser runtime; you can also run
   `bolttorrent.exe` from `dist\` without installing.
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

Everything else is set in the window (Ctrl+,): theme and language, tray and start with Windows, speed limits
and their schedule, peer caps and queues, the network of each tab (encryption, DHT and uTP for Air; also UPnP
and LSD for Intake), the blocklist, banned peers and Intake's proxy, I2P, folders and categories, watch folders,
Torznab indexers and search plugins, notifications and e-mail, the Web UI, the local API and log detail. Windows reserves port ranges for Hyper-V and WSL; if the port you set is one of them,
BoltTorrent takes a random one and says so in the journal.

## What is guaranteed

For **Air**, every byte goes through the adapter:

| What | How |
| --- | --- |
| Outgoing sockets (trackers, peers, DNS) | Bound to the adapter: its IP as the source address plus `IP_UNICAST_IF`, so no other interface can carry them |
| Incoming connections | Listened for on the adapter's address only, never `0.0.0.0` |
| Tracker names | Resolved by BoltTorrent's own DNS client through the adapter; the system resolver is not used |
| Magnet and http links | Only inside Air's live session: trackers, DHT and the http fetch all go through the adapter and its DNS |
| DHT and uTP | Off by default; when on, bound to the adapter. LSD, UPnP, NAT-PMP and I2P are never used. Private torrents get no DHT and no peer exchange |
| Adapter lost or its IP changed | Checked every second. Air's session stops, its port closes, no announces; it restarts by itself when the adapter is back |
| Air files | Read-only storage and no downloading for every Air torrent. A hash mismatch is an error, and nothing is reported to the tracker |

**Intake** runs in a separate session on Windows' normal routing and DNS, so the adapter coming and going
never stops a download. And for both:

| What | How |
| --- | --- |
| Intake files | Written only to the chosen download folder. Deleting a download with its files never touches Air's files |
| Player and API | A server on `127.0.0.1` only: random token in the player's paths, the API is opt-in and checks `Host` |
| Web UI | Off by default. On "all addresses", connections that arrive on Air's adapter are closed at once; Air's adapter is used only if you pick it, with a warning. Its port is forwarded only through Intake. What Air forbids (moving, renaming, deleting files) answers 409 |
| Embedded tracker | Off by default; never listens on Air's adapter, and a new Air address is refused at once |
| App traffic | E-mail, RSS, search plugins and DynDNS use the regular network; the country database and tracker lists go over Intake's network (its binding and proxy). Nothing new is bound to Air's adapter, and Air peers' addresses never go to the system DNS |
| Restart | BoltTorrent, not rqbit, restores the list: nothing starts before it has its tab, storage and place in the queue |

## Keyboard

| Keys | Action |
| --- | --- |
| Ctrl+1 / Ctrl+2 | Air / Intake |
| Ctrl+O, Ctrl+V | Add a torrent, paste a link |
| ↑ ↓, Enter | Move in the list, open details |
| Space, Del | Pause or resume, remove |
| Ctrl+click, Shift+click, Ctrl+A | Select several |
| Ctrl+Shift+A | Invert the selection |
| Ctrl+E | Open the destination folder (Classic) |
| Ctrl+Alt+L | Lock the window |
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
For qBittorrent clients (VueTorrent, Sonarr, Radarr) use the Web UI instead: it speaks qBittorrent's WebAPI v2.

## Build

You need Rust (MSVC toolchain), Visual Studio 2022 Build Tools with the Windows SDK, and CMake on `PATH`.

```powershell
cargo build --release -p bolttorrent-desktop    # bolttorrent.exe
cargo build --release -p bolttorrent            # the classic GPUI window, bolttorrent-classic.exe
```

`tools\deploy.ps1` builds both exes, updates `dist\`, installs them into `%LOCALAPPDATA%\Programs\BoltTorrent`
(Start menu shortcut, Settings > Apps entry; the autostart entry and the `.torrent` / `magnet` handlers are
pointed there too) and restarts BoltTorrent: a running copy is asked to quit with `bolttorrent.exe --do quit` (like the tray menu's
Quit, so the list is saved), and the installed build opens. The previous `.exe` files in `dist\` move to `dist\old\<time>\`.
`-NoBuild` installs what is already built (the first install), `-NoRestart` leaves a running copy alone.
Uninstall from Settings > Apps, or run `uninstall.ps1` in the install folder; seeds and settings in
`%APPDATA%\bolttorrent` stay. If the linker fails with `LNK1104` (the path to `target` is too long), use a short
one: `$env:CARGO_TARGET_DIR = "C:\sb-target"` (`deploy.ps1` already does).

## Tests and checks

None of these open a window on screen.

```powershell
cargo test -p librqbit-dualstack-sockets                       # binding to the adapter
cargo test -p bolttorrent-core                                    # engine: Air on the adapter, Intake apart, queue, ratio limit, kill switch, DNS, port
cargo test -p bolttorrent-services -p bolttorrent-desktop            # services, local server, GPUI window logic
cargo test --workspace                                         # everything, rqbit's tests included
```

- **The window without the engine**: run `bolttorrent.exe --demo` (or pass flags like `--mode intake --scenario lost|empty --theme light --lang ru --open gate|details|settings|logs|create|rss|search|plugins|sessionstats --brush 10-6`). A demo engine with believable data stands in.
- **Screenshots of every view**: `tools\gpui-shots.ps1` (`--offscreen --shot`). `-Lang ru` takes them in Russian.
- **The real window with the real engine, off screen and without focus**: `bolttorrent.exe --config <config.toml with its own data_dir> --offscreen --shot <out.png>` takes screenshots of the live build without focusing or showing a window.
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
| `crates/i2p_sam` | `librqbit-i2p-sam`: the SAM v3 client for Intake's I2P |
| `crates/upnp` | UPnP and NAT-PMP port forwarding (Intake only) |
| `crates/bolttorrent_core` | The engine: Air's adapter-bound session with the kill switch, Intake's session, queue, share limits, placing files, v2, I2P, embedded tracker, history, journal, `seeds.json` |
| `crates/bolttorrent_services` | Shared desktop services: app settings, RSS & feeds, Torznab search and search plugins, local stream/API server, Web UI and WebAPI v2, watch folders, notifications and e-mail, log file, Windows integration |
| `crates/bolttorrent_desktop` | The main GPUI + GPUI Kit window (`bolttorrent.exe`), single-instance IPC, system tray, views |
| `crates/bolttorrent` | The classic GPUI window (`bolttorrent-classic.exe`) |

Development notes, what was checked and what was not: [docs/STATUS.md](docs/STATUS.md) (in Russian).

## Credits and license

BoltTorrent is built on [rqbit](https://github.com/ikatson/rqbit) by Igor Katson (the BitTorrent engine).
Its desktop window is built in Rust with [GPUI Kit](https://gpui-kit.com) and GPUI. Changes to rqbit are listed in [NOTICE](NOTICE).
Icons: [Phosphor Icons](https://phosphoricons.com) (Bold and Fill, MIT).

Apache-2.0, like rqbit. See [LICENSE](LICENSE).
