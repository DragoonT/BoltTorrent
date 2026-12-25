<!-- of the source: docs/releases/2.8.2.md is written from this by py -3.12 tools/films/release_page.py 2.8.2 -->
# BoltTorrent 2.8.2: every torrent has a face

![BoltTorrent 2.8.2: every torrent has a face](../media/releases/2.8.2/cover.svg)

A row of the list now tells what is in a torrent and how its day went. Your torrents can go through a VPN from inside BoltTorrent, without
another program. The speed menu, Statistics and the awards are new too, and the program speaks Polish.

<table>
<tr>
<td width="50%" valign="top">{{film rows | A plain row opens into its day: every hour leaves a column over the bar. At ten copies the tree at its end jumps to the name, and then every row has a face and its last 24 hours}}<br><b>The rows tell their day.</b> A picture of what is inside, how much you sent and who is connected now. The columns over the bar are the last 24 hours, and at its end stands what the torrent grows into next. A quiet one says when it was last taken.</td>
<td width="50%" valign="top">{{film vpn | A WireGuard file is dropped on BoltTorrent and a tunnel opens for the torrents alone. When it breaks they wait, while the browser, mail, music and chat run on past it}}<br><b>Your VPN, for torrents only.</b> <b>Settings → VPN</b> finds the VPN on your computer. Or drop a WireGuard or AmneziaWG file on the window: BoltTorrent connects it by itself, without a driver or administrator rights, and the rest of your computer stays outside. <a href="../VPN.md">How it works</a></td>
</tr>
<tr>
<td valign="top">{{film speed | The speed slider is dragged from no limit to 2 MB/s. The 6.2 MB/s over it turn amber and fall off, and one press on “No limit” brings the speed back}}<br><b>Drag your speed.</b> The speed menu has a slider for download and one for upload. The speed you have now lies on the same scale, and what a limit would take off it turns amber while you drag. One press brings the old limit back.</td>
<td valign="top">{{film awards | The pointer passes along a path of four trophies. A balloon bounces on a cloud, a rocket loops the loop, a planet twirls its ring and a galaxy swallows its arms, while the line of the path fills up to the next step}}<br><b>Trophies that play.</b> Point at any of the 65 and it does something of its own: a rocket loops the loop, a planet twirls its ring. The steps of one thing are one path now, and the nearest awards stand on top.</td>
</tr>
<tr>
<td valign="top">{{film stats | One giant day presses the others flat. Its column folds down, the others grow to where they can be read, and the pointer pulls along three days to add them up}}<br><b>One huge day hides nothing.</b> In Statistics its column is cut, and the scale says how far it really goes. Pull along the days to add them up. A star marks the best one, a small cup the day of an award.</td>
<td valign="top">{{film column | Plus is pressed three times under “At a time”. Each time a waiting download starts, gets the time it will be here and leaps to its place in “What comes next”}}<br><b>What comes next.</b> With no torrent selected, the column beside the list says what needs attention, what finishes next and at what time, and what is done. The rules for new downloads are changed right there.</td>
</tr>
</table>

**Three more** in two groups. A click opens a group, and each line in it shows its film.

<details>
<summary><b>The window</b>: menus nearly everywhere, columns to drag</summary>
<br>

<div align="right">

{{open menus | A menu nearly everywhere. The right button, and what can be copied is there | The right button opens a menu on a filter, on the free disk space and on a torrent. The list of “Copy” opens beside its line, and the pointer goes there straight over “More” while the list stays.}}
On a tile, a part of the status bar, a filter, a day in Statistics, an award or a setting. The lists of a menu open beside their line, and you can go there straight, over the other lines.

{{shut}}
{{open classic | Columns to drag in Classic. As wide as the longest name | The edge of the column Address is dragged until long host names are read in full. Two other columns make room, and a double click puts everything back.}}
In **Peers**, and the name in **Files**. The width is kept, and a double click on the edge puts it back. Each file says its percent now, and the line with the filters and their crosses stands over the table with any filter on.

{{shut}}

</div>

</details>

<details>
<summary><b>On a home server</b>: a VPN without a second container</summary>
<br>

<div align="right">

{{open server | A server with a VPN of its own. One file, no second container | Two containers become one: vpn.conf moves into BoltTorrent's config folder, and nothing leaves until the VPN answers.}}
Put the WireGuard or AmneziaWG file into the `config` folder and set `BOLTTORRENT_VPN`. Every torrent goes through it from the first moment, and waits while it is down. [How to set it up](../SERVER.md)

{{shut}}

</div>

</details>

**Also:** BoltTorrent opens where you left it and as big as you left it, also when it starts in the tray. The list no longer lags under the pointer. The Web UI has the VPN in its settings. DHT and uTP work through a proxy that carries UDP. On some computers with Windows the program crashed unseen each time it was closed, after everything was saved: it closes cleanly now. It also quits sooner. A router that refuses to forward the port is asked less and less often, and the log names its reason once. A link or a file that starts BoltTorrent gets the trackers of your list from the web too.

Thank you to **@jasiek252**, who translated BoltTorrent into Polish (#76). **@Aerglonus** asked for a VPN from a file (#75). **@Mumbis** found the crash nobody saw (#80), **@brabrobri** what a stubborn router does to the log (#77), and **@rmn02110** the slow goodbye on a Mac (#78) and the trackers that came too late (#79). **@UkrZilla** asked for the columns and the filters in Classic (#81, #82).

<!-- only here -->
[Download](https://github.com/Piwqust/BoltTorrent/releases/tag/v2.8.2) · [All changes](../../CHANGELOG.md)
<!-- /only here -->
