# Seeding through a VPN

[Back to the README](../README.md)

An extra for people who publish torrents of their own and want them to go out only through a VPN. It is a separate
network, **Air** for short. It is off, and out of sight, until you turn it on.

[Do I need it?](#do-i-need-it) · [Switch it on](#switch-it-on) · [Two networks](#two-networks) ·
[When the VPN drops](#when-the-vpn-drops) · [Which VPNs work](#which-vpns-work) ·
[Can peers reach you](#can-peers-reach-you) · [A release on a private tracker](#a-release-on-a-private-tracker) ·
[What is guaranteed](#what-is-guaranteed) · [What it does not do](#what-it-does-not-do) ·
[Downloads through a VPN](#downloads-through-a-vpn)

## Do I need it?

Only if you seed files of your own and want nothing of that to leave around the VPN. To download and seed as with any
torrent client you need neither a VPN nor this page.

Most clients let you *prefer* a network interface. BoltTorrent **binds** every socket of Air to one adapter: trackers,
peers, DNS, DHT and uTP all leave from the adapter's own address with `IP_UNICAST_IF` set (`IP_BOUND_IF` on a Mac), so
the system has no other route to pick.

## Switch it on

1. Turn your VPN on.
2. In **Settings → Network**, at the end of the page, switch on **Seed through a VPN**.
3. Pick the VPN's adapter in the list under the switch. No restart is needed. If the one you pick does not look like a VPN,
   the page says so: peers and trackers would see your ordinary address.

From then on the add dialog asks whether a torrent is for downloading or for seeding your files through the VPN. For
seeding it asks for the folder with your files and shows at once whether every file is there and has the right size. The
files are checked before seeding starts.

Both kinds stand in one list. If you prefer a tab for each, there is a switch in **Settings → Layout**.

To turn it off again, remove its torrents from the list first. After that the window does not mention it any more.

## Two networks

| | **Regular network** | **Air**, seeding through a VPN |
| --- | --- | --- |
| For | Everything a torrent client does: `.torrent`, magnet or http link, a queue, seeding up to a ratio | Seeding your own files, for example a release you published |
| Network | Your regular connection, with DHT, PEX, UPnP / NAT-PMP, LSD and optional I2P or SOCKS5 | Only the adapter you pick, with a kill switch. DHT and uTP off by default |
| Files | Written only to the download folder; never touches Air's files | Checked before seeding starts and opened read-only; nothing is ever downloaded |
| If the VPN drops | Carries on | Stops at once, no announces, resumes on its own |

The two run in engine sessions of their own. A magnet or http link is looked up in the network it goes to. For seeding
through the VPN that is the adapter, so without the adapter such a link cannot be opened.

## When the VPN drops

- The sockets are tied to the adapter, so nothing can get out another way from the first moment
- Within a second BoltTorrent sees that the adapter is gone or has another address. Air's session stops, its port closes
  and nothing is announced, even while the program is busy with a long command
- Downloads go on over your regular connection
- When the adapter comes back, Air resumes by itself. The gap is hatched on the graph

**Air health** says why seeding runs or stands: the adapter, the port, incoming peers, trackers and the last day by the
hour. Open it from **Tools → Air health…** in Classic or from the command palette (Ctrl+P).

## Which VPNs work

Any adapter that has an address and that Windows lists in Network Connections: WireGuard, OpenVPN (Wintun or TAP),
Tailscale and other VPN or tunnel adapters. On a Mac those are the `utun` interfaces the VPN app makes.

BoltTorrent does not set up the VPN. It only refuses to seed through anything else.

## Can peers reach you

**Settings → Network** answers it under **Can peers reach Air?** The answer comes about ten minutes after Air started.

- If your VPN forwards a port to you, enter it as **Port for incoming connections**
- If the port is seen outside under another number, put that number into `announce_port` of the
  [configuration file](INSTALL.md#the-configuration-file)
- If the VPN forwards no port, no peer can connect to you. You still reach the peers whose own port is open

Air never asks the router to open a port: that would not go through the adapter.

## A release on a private tracker

After you publish, download the `.torrent` **from your own upload's page**, because that copy carries your personal key.
Seed that one. BoltTorrent verifies the pieces and reports a complete source (`left=0`) to the tracker.

## What is guaranteed

For **Air**, every byte goes through the adapter:

| What | How |
| --- | --- |
| Outgoing sockets (trackers, peers, DNS) | Bound to the adapter: its IP as the source address plus `IP_UNICAST_IF` (`IP_BOUND_IF` on a Mac), so no other interface can carry them |
| Incoming connections | Listened for on the adapter's address only, never `0.0.0.0` |
| Tracker names | Resolved by BoltTorrent's own DNS client through the adapter; the system resolver is not used |
| Magnet and http links | Only inside Air's live session: trackers, DHT and the http fetch all go through the adapter |
| DHT and uTP | Off by default; when on, bound to the adapter |
| LSD, UPnP, NAT-PMP, I2P, the proxy, web seeds | Never used: that traffic would not go through the adapter |
| Adapter lost or its IP changed | Checked every second. Air's session stops, its port closes, no announces; it restarts by itself when the adapter is back |
| Air's files | Read-only storage and no downloading for every Air torrent. A hash mismatch is an error, and nothing is reported to the tracker |

And for both networks:

| What | How |
| --- | --- |
| Downloaded files | Written only to the chosen download folder. Deleting a download with its files never touches Air's files |
| Player and local API | A server on `127.0.0.1` only: a random token in the player's paths; the API is opt-in and checks `Host` |
| Web UI | Off by default. Set to answer any device, it closes connections that arrive on Air's adapter at once; it answers there only if you pick that adapter's address yourself. Its port is forwarded only on the regular network |
| App traffic | Updates, e-mail, RSS, search plugins and DynDNS use the regular network; nothing of them is bound to Air's adapter |
| Restart | BoltTorrent restores the list itself: nothing starts before it has its network, storage and place in the queue |

A way around any of this is a security problem: [SECURITY.md](../SECURITY.md) says how to report it.

## What it does not do

- It does not hide what you share: peers and trackers see the address of your VPN
- It does not open a port at your VPN
- It does not cover the rest of the program: downloads, updates, RSS, search and e-mail use your regular connection

## Downloads through a VPN

That is another setting, and it does not need Air. In **Settings → Network → Network adapter** pick the VPN's adapter:
downloads then go through it only, and stop while it is gone. **Follow Windows** (on a
Mac, **Follow macOS**) puts back the usual way.

Downloads and Air cannot share one adapter.
