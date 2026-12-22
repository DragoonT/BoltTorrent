# Changelog

What changes for you in each version. BoltTorrent shows the same list in the window of a newer version,
and at any time in **What's new**. The list in Russian: [CHANGELOG.ru.md](CHANGELOG.ru.md).

<!-- One "## X.Y.Z — YYYY-MM-DD" per version, newest first, with plain "- " items: one change each,
in the words of the person using BoltTorrent. What is not released yet stands under "## Next", written in the
commit that makes the change; tools/release.ps1 gives it the version and the date. A released version starts with
its cover and a link to its story (docs/releases), then the items under "###" headings. bolttorrent-sign puts the
items into the signed update file. -->

## Next

### New

- Free up space: click the free space in the status bar to see your disks and what you have finished on
  them, biggest first or longest without uploads. Tick what you no longer need: you see at once how much that
  frees and whether your downloads will fit. If another disk of yours has the room, “Move to E:…” takes them there, and
  they seed on. Downloads that stopped for lack of space go on once there is enough.
- The search in Settings and Ctrl+P understand what you want, not only what a setting is called: “at night”, “don't seed”,
  “bigger text”, “port closed”. The best match comes first, the words may stand in any order, and one it does not know
  does not get in the way: “where to save movies” finds the download folder. One wrong letter is forgiven, and a word
  typed in the other keyboard layout is still found.
- Settings → Network says whether others connect to you, by counting those who did; no outside service is asked. When nobody
  does, it tells which port to open on the router and for which address, or asks the router for you.
- “Don't seed” in Settings → Queue and seeding stops a download as soon as it is finished.
- Notifications can come without a sound: Settings → Notifications → “With a sound”.
- Classic: when several filters are on (a state, a category, a tag, a tracker, the search), a line over the table
  names them and says how many torrents are left. Click one to remove it, or “Reset” to remove them all.
- Classic: type the first letters of a name over the table to go to that torrent. Page Up and Page Down move by a
  page, and with Shift they select it. Shift+Del asks whether to remove the torrent with its files. Alt or F10 goes to
  the menu bar, and the arrows walk along it.
- Drag a download to its place in the queue, in Tablo and in Classic. A line shows where it lands, several
  picked ones go together, and the list scrolls when you reach its edge. Alt+↑ and Alt+↓ move all the picked ones.
  Every waiting download says its place, such as “2nd in line”. When the list is in another order, it says so and
  offers to show the queue.
- Pick several torrents in Tablo, and the panel on the right speaks of all of them: how much is left, the speeds,
  what they have in common, and buttons that act on every one.
- Why is it slow? The details of a download that is slow or stands now say the reason in one sentence: its place in the
  queue, a speed limit and whose it is, no seeds, silent trackers, a full or slow disk, nobody able to connect to you. Where something
  helps, its button is right there. When nothing is wrong, there is no line.
- Search works from the first minute. With no source of your own it looks in the Internet Archive for old films,
  music, books and programs. Python and Jackett are not needed for that. Once you add a source of your own, the
  Archive steps back.
- Search says what you already have. Such a result reads “In the list” or “Downloading · 42 %”, and pressing it shows
  the torrent.
- “Download new episodes”: press it on an episode in RSS and the next ones will download by themselves. The title is
  taken apart for you: the series, which episode to start from, the quality. What fits now is shown beside it, and
  there is no mask to write.
- “Download new episodes” on a search result does the same: from a feed that has the series, or from the search itself
  when Jackett or Prowlarr found it.
- A torrent removed from the list by mistake comes back: press Bring back in the note or Ctrl+Z within ten
  minutes. It returns to its place with its category, limits, queue position and counters, and its files are
  not checked from the start. Several removed one after another come back together. A removal with the files
  cannot be undone.
- F1, or ? outside a text box, shows the keyboard shortcuts that work here and now: for the selected
  torrent, the list and the window, on one screen. Any key closes it, and a shortcut you have just read
  works at once.
- The folder in the add dialog opens a menu of the last folders you used and the folders of your categories, with the
  free space on each drive. Choosing a category's folder files the download there too. The list keeps ten folders and
  can be cleared.
- Several torrents are added in one window. Files dropped or picked together, links pasted together and anything that
  comes while it is open stand in one list with their names and sizes. The folder and the “Download” button are for
  all of them; open a line to pick its files.
- Share a folder or a file with a friend by link. Open “Share a folder or file…” (it was “Create .torrent”; Ctrl+P finds
  it by either name) or drop it on the window, press Enter, and copy the link: there is nothing else to fill in. The form for a tracker is next to it, and the window
  opens on the one you used last.
- Month in review, in Statistics: how much you sent and received in the month and how that compares with the month
  before, the torrent that gave the most and how many full copies that makes, and the busiest day. Earlier months
  are in the menu beside it. “Picture” draws the month as an image to copy or save. The torrent's name is on it
  only if you tick it.
- Report a problem without giving yourself away: the technical page of the log has “Copy for a report”. It copies the
  version, your system and the last 200 lines ready for GitHub, without names of torrents, addresses and folders.
- Every new version has a window of its own now: its cover, the main things with pictures and short films, then all
  changes by subject and what came in the versions you skipped. Press a picture to see it larger. The button that
  updates and restarts is there too, and shows how far the download is. The same window tells what your own version
  brought, with the note after an update.
- A button lights up in the title bar when there is a new version. A ring shows how much of it is downloaded, then
  the button says Update. A press shows what's new and never restarts BoltTorrent by itself. When BoltTorrent cannot
  update itself, the button says why and what to do. The notes that popped up for new versions are gone.
- On a Mac BoltTorrent updates itself, as on Windows. A new version is downloaded and checked while you work, and goes in
  when you quit, at the next start or when you press the button. BoltTorrent is away for about a second. If the new
  version does not start, the old one comes back by itself. A copy on a Mac with Apple silicon that was made for Intel
  is replaced by the native one.
- On a Mac BoltTorrent started from the disk image or from Downloads can move itself into Applications: it starts from
  there and puts the image away.
- Check only the files you choose. Right-click a file or a folder in the Files tab and take “Check file”, or pick several
  lines with Ctrl or Shift first. Only these files are read, so one film in a torrent of a terabyte takes seconds. A paused
  torrent stays paused, a running one goes on meanwhile. The file's line then says whether it is whole or damaged, or which
  neighbouring file the rest depends on. If a file is longer than it should be and the rest of it is whole, BoltTorrent
  offers to cut off the extra bytes. “Mark as complete” offers the same check for the files that stop it and then goes on by
  itself. The Web API has it as `torrents/recheckFiles`.

### Easier

- On a new install, deleting a torrent with its files sends them to the Recycle Bin, so they can be brought back. If you
  already use BoltTorrent, nothing changes: the choice is in Settings → Downloads.
- Awards have a card of their own in Statistics, right under the chart. The newest one stands large: its trophy arrives
  with its scene the first time you see it, then lives calmly. Beside it are the earlier ones and the next ones, which
  fill with colour as you get closer and say what is left: “1 day to go”, “78 copies to go”. Point at a trophy to wake
  it and read what it is for, click it to find it among all the awards.
- Every award has a new trophy animation in two parts. When you earn an award or open it, its trophy arrives with a
  short scene of its own; after that it stays calm and moves only a little for as long as you look at it. Point at a
  trophy in the list and it comes alive too. Several trophies, such as the owl, the chest and the cake, are drawn anew.
- The mini window can pause and resume everything and open the main window.
- The tiles over the list answer at a glance: when the queue will be done, how much of it is here and what
  happens then; what each of the last seven days brought (click for the statistics); and the upload over the
  same time as the big chart.
- In a low window the tiles fold into one line, so two more torrents fit in the list. Ctrl+H folds and unfolds
  them by hand. In a wide window all of them share the room, not the chart alone.
- With nothing selected, the column beside the list shows the latest finished downloads with their whole names,
  then what happened. The rules of the queue are one line that leads to Settings.
- In the tray menu “Quiet” is now “Quiet mode”, and “Pause all” and “Resume all” are gray when there is nothing
  for them to do.
- “Resume all” starts only what “Pause all” stopped, in the window, the tray and the mini window. A torrent you had
  paused yourself stays paused, and a note offers to start it too.
- The theme button is gone from the title bar: one careless click changed the whole look. The theme is in
  Settings → Appearance and on Ctrl+Shift+T. Speed limits now show only in the title bar, beside a gauge and with
  their numbers.
- The status bar no longer repeats the tiles. When your downloads will not fit on the disk, the free space there
  turns amber and says how much is missing, in Classic too.
- Settings are easier to find your way in. “Queue and seeding” (it was “Connections”) says how much downloads and seeds at
  once and when seeding stops; all about peers is in “Network”. “Remote access” (it was “Access”) stands next to Network and
  Privacy. Moving from qBittorrent, the copy of your settings and a new “Reset settings” are together at the end of
  General.
- When something is wrong in Settings, the way out stands beside it. You can go back to a port another program had taken,
  open the web interface to a phone and copy the address to type there, set the missing password, or go to the proxy that
  turns other settings off. A folder on a drive that isn't connected and a program that is gone are told where you chose them.
- The settings are written alike: “Remember folder” is a switch like the others, minutes and seconds say how many hours or
  days they are, and the fine tuning in Advanced says who it is for.
- The offer to bring torrents over from qBittorrent can be closed for good; it stays in Settings → General.
- Classic: the percentage stands beside its bar and is easy to read in every theme. Finished torrents have paler bars,
  and a torrent whose files are gone no longer says 100%.
- Classic: “Compact” rows show 20 torrents where they showed 13. The table's header and the sidebar are lower too.
- Classic: columns, row height, groups and the double click are in the View menu and in the right click on the table's
  header, not behind a toolbar button. Quiet upload is the first line of the speed limits menu; a right click on the
  toolbar brings its button back.
- Classic: the Torrent menu has Rename (F2), Search DHT, Check first and Mark as complete. “Fit all the columns” in
  the header's menu sets each width by what the column shows.
- Classic: a narrow window keeps the time left and shows longer names. Numbers in a column stand exactly under each
  other.
- Classic: the sidebar reaches every tracker and folder, a long list opens with “12 more”. The speed graph has its
  height and time written on it, and the speeds themselves stand once, in the status bar.
- Classic: on the General tab a value stands right after its label, and the facts are in groups: the download, the
  swarm, the folder and dates.
- The bar in the list is one bar now, in rows and in the table. For a download it shows how much is here; for a finished
  one, how much of it you gave back on the way to its limit or the next milestone. It no longer turns into a map of
  pieces, which made a download at 22% look full. The map is in the details, and the milestone's mark (a sprout, a tree)
  stands after the name.
- A seeding torrent says how much it gave back and of how much: “sent 140 MB of 3.4 GB”. Without a limit it says how far
  the next milestone is: “14.8 GB more to 50×”.
- A row's buttons (pause, play, folder, menu) come under the pointer in the bar's place, so its percent and speed stay in
  sight. In a list too narrow for a bar they stand where the speed is, as before.
- A torrent in error has the whole width for its sentence and a “Fix” button that opens “What to fix”. The table names
  the cause in its narrow column: “the disk is full” instead of the beginning of a sentence.
- Rows keep their places while the pointer moves over the list or a menu is open. Sorted by speed they no longer swap
  under your hand, and a torrent you pause stays put. The order catches up when the pointer leaves the list or rests for
  ten seconds.
- After you remove a torrent, the next one in the list is selected.
- One row over the list instead of two, so one more torrent fits. The filters and the category stand on the left, the
  order and the search in the list on the right, then Find torrents, RSS and Add. The order, its other way round and the
  view (Rows or Table) are one menu. Its button names the order when it is not the usual one.
- The bar for several picked torrents shows only the commands that apply to them, and “⋯” opens the torrent menu for all
  of them. It is there when the panel on the right is not: with the panel open, the panel speaks of them.
- In Tablo's list, type the beginning of a name to go to it. PageUp and PageDown move by a screen, with Shift they
  select it. In both looks ↓ goes from the search box to the first torrent found.
- When nothing in the list has the name you typed, a button looks for it with Find torrents.
- The speed chart of a download shows the time before you opened its details too: the last half hour, day, week and
  month. It opens on the shortest one with something in it, and there is no empty box any more.
- The details in Tablo begin with what you open them for: how long a download still takes, how it goes, where it lies and
  its files. The pieces and the technical facts come last. An error is said once, with how much room a full disk lacks.
- In Tablo’s details ▷ always means “go on”, and the player has a clapperboard, as in the list. A finished torrent on
  pause has ▷ too: it seeds on with one press.
- Options of a torrent save by themselves: a choice at once, a box on Enter or when you leave it, and a tick says so. Esc
  puts back what was there. Before, a category picked without “Save” was lost when you clicked another torrent. A category
  that would move the files asks first and says where to. What does not apply to a torrent is not offered.
- The Files page of a torrent begins with the files: one line over them ticks all of them or none, orders them and opens
  the playlist. The box to find a file comes when there are 20 or more.
- A peer in Tablo’s details takes two short lines: its program and speed, then its address and how much came from it. The
  address is no longer cut. “Connected” and “All” are a switch. To ban a peer, right-click it: the icon for that is gone.
- The Trackers page begins with whether they answer, with the button that asks them again beside it. Each tracker has a
  sign of its state and says in plain words what is wrong. The box for new ones opens from “Add trackers…”.
- The log of a torrent begins right under its switch: clearing it is a small icon at the end of that line.
- In a narrow window the tabs of Tablo’s details stay words. The ones without room are under “More”, and Files comes second.
- With Tablo’s right column hidden, the details that slide in over the list are the same as the column’s: the same order,
  tabs and buttons. Before, they were a different page with its own layout.
- The Speed tab of Classic shows the torrent you picked: what it received, or gave away after the download, over half an
  hour, a day, a week or a month. The chart of all torrents is one click away, and the choice is kept.
- A slow search source no longer holds back the others. Results appear as each one answers, and the window names those
  it still waits for.
- Search is calm: name, size and seeds stand out, and each row has one quiet button that speaks up under the pointer.
  The exact filters are behind “Filters”, and the footer says who answered and who did not.
- Search works from the keyboard: arrows walk the results, Enter downloads, Ctrl+Enter downloads without questions,
  Shift+F10 or the right button opens a menu, Ctrl+F goes back to the box.
- The add dialog opens over Search and RSS and gives them back: look at the files, change your mind, and the results
  are still there.
- The RSS window is for reading: feeds take one line each with the number of new items, and what you can do with a
  feed is in its menu. Items look and work as in Search, with a filter by name.
- An item of a feed remembers which torrent it became, whatever that torrent is called. It reads “Downloading · 42 %” or
  “In the list” after a restart too, whether you added it or a rule did.
- A feed that moved or got a new key no longer has to be added again: “Change the address…” keeps its items and rules.
- RSS rules read as words: each says what it takes and when it last did, and has a switch. A rule opens on a page of
  its own, where you see what fits while you write and how many downloads saving will start.
- “Where to search” is one window for every source: the Internet Archive, the sites you added and your Jackett or
  Prowlarr, each with a switch and explained in plain words. It replaces the plugins window.
- Tooltips are quicker to read in a row: only the first one waits, the next button answers at once. After
  you press a button its tooltip stays away until the pointer leaves, and tooltips stand a little lower,
  clear of the button.
- Windows and menus open and close cleaner: the list no longer shows through their words on the way.
- Notes at the bottom of the window take less room: the same news again joins the note that is already there
  ("Torrents added: 5"), at most three stand at once, and an error is red at a glance. The time of a note
  stops while the pointer is over it and while the window is hidden, an error stays until you close it, and
  Esc or a pull to the side closes one.
- The question before a removal is short and stays still: it names the torrents with their sizes, ticking
  the box moves nothing, and only a deletion that cannot be undone is red. Enter removes from the list but
  never deletes files for good: that takes a press of the button, which says how much goes.
- The lock screen tells when Caps Lock is on.
- "Category, tags, limits" is lighter: it shows the category and the tags, and the limits on one line that
  opens with a click. Tags are chips: give one to all the chosen torrents or take it off all of them. The
  boxes hold what is set now, and the dialog says what will change before you apply it.
- The command palette (Ctrl+P) opens with a few likely commands instead of fifty: the ones you ran last,
  those for the selected torrent and the common ones. The rest come as you type, the best answer first, in
  English or Russian, also in the wrong keyboard layout or with a letter wrong. Its last line looks for your
  words on the web.
- The add dialog says how much space is missing before the download starts, counting only the ticked files. It also
  says when the drive is not connected, when the folder cannot be written to, and when a category chose the folder.
- “Remember folder” moved into that menu. When it is off, no folder is kept, the recent ones included.
- The add dialog is calmer. The torrent's name and size are at the top, then the folder, one line with the other
  options, and the files. The download's own folder is now the first line of the files and is renamed there like the
  rest. The pencil shows under the pointer; F2 does the same from the keyboard.
- When a torrent has many files, its folders start closed, so a season is ticked with one click. The magnifier above
  the files (Ctrl+F) finds them as you type, by a part of the name, *.mkv or /regex/, and “Only these” ticks what it
  found.
- A torrent that is already in the list opens a dialog that says how far along it is and leads to it. When it brings
  trackers the one in the list does not have, you can add them there with one button.
- Links are looked up at the same time instead of one after another, and “Download” does not wait for them: each is
  added once its files are found. Files and links have one window and one command, “Add torrent or link…”, and a link
  pasted into the window opens at once.
- A link to a web page is told from a link to a torrent. The add dialog looks at what the address gives before anything
  can be downloaded, and when it is a page it says so and opens it, so you can copy the right link there.
- “Create .torrent” shows how many files you chose and what they weigh, starts with Enter, and gives a magnet link
  when the torrent is ready, unless it is private.
- While you drag files over the window, it says how many torrents you are adding. This works over the open add dialog
  too, and “Create .torrent” takes a folder dropped on it.
- Statistics starts with what you look for: how much, on which days, and which torrents give the most. That list
  follows the period you picked (today, 7 or 30 days), can go by category or tracker, and a click opens the torrent.
- The hours of the week show when you usually exchange: one big night no longer pales all the others, and an hour
  without traffic is gray. The ratio line starts from zero, so a small dip looks small.
- The log opens on events by the day. Show only downloading, seeding or problems, or one torrent; click an
  entry to open its torrent. What happened several times in a day is one line, and so is a tracker that failed
  for several torrents. “Clear all” is no longer the loudest button there.
- What to fix: only the first way out is a bright button, and “Hide” shows under the pointer.
- The list of a qBittorrent on another computer looks like your own: the state's icon stands before the name, and
  what is not there is empty instead of a dash. A wrong password says where the right one is set.
- An update hardly interrupts: the new files are unpacked and checked while BoltTorrent is still open, and it closes only to
  let them in. If there is no room or something is wrong with the files, it stays open and says so. A version that was
  downloaded before you switched the computer off goes in at the next start, before the window opens.
- Settings → General → Updates says in one sentence how it stands with a new version and has the one button that
  helps. Show opens what is new in it, and in the version you have.
- Check for updates answers where you pressed it and no longer takes you to Settings. Once there is a new version,
  the menu and the command palette say Update to 2.7.0…, and What's new in BoltTorrent opens the changes of the
  version you have.
- BoltTorrent does not restart for an update while something is open in its window: a torrent being added, Settings,
  what a search found, words in the filter. After an update it opens where it was, on Statistics too.

### Fixed

- When another torrent uses the same files, “Delete with files” now says so and keeps them. It used to ask for a
  different folder.
- The mini window shows uploads too. With one list it counts both networks; it used to say that nothing was
  going on while files were being sent.
- The journal beside the list says “yesterday” instead of a time that read as today's.
- “Move up in queue”, “Move down in queue” and Alt+↑ / Alt+↓ move a download by one place again. Once some downloads
  had finished they left it where it was or sent it to the end of the queue.
- Classic: the toolbar's right-click menu opens whole, hints no longer cover menus, and “Create torrent” names its
  real shortcut, Ctrl+Shift+N.
- Classic: with thousands of torrents the window no longer slows down as the pointer moves over the table. With larger
  text the settings button stays inside the window.
- Classic: at the first start in a small window the “Add torrent” button is no longer cut in half.
- A long category or a dozen tags no longer push a torrent's name out of its row.
- Searching for the same words again no longer opens a second equal tab.
- A rule with no words can no longer be saved by accident for every feed: it would have downloaded everything.
- A filter or a search that hides the selected torrent no longer leaves the right column empty for a second.
- Enter in the add dialog starts the download. It used to do nothing, and the keyboard had to walk to “Download” with
  Tab.
- Enter presses the main button of a dialog also after you clicked a box in it. It used to tick the box once more. Space
  is the key for boxes, and what is deleted for good still takes a press of the button.
- When the files of a link are not found, the add dialog says why in your language, keeps the folder you chose, and
  lets you edit the link or pick another file.
- A long file name in the add dialog takes one line and keeps its end, so the episode number stays in sight.
- When a .torrent can't be created, the reason is said in your language.
- The list no longer shows through the area for dropped files.
- The big figures of the Statistics window of its own are set as in the main window.
- On a Mac the window of the disk image shows its picture with the arrow also when another BoltTorrent image is still
  open.
- macOS no longer asks about your folders and the local network again after each new version. The first start of this one
  asks for the last time.
- With “Delete with files” chosen for the share limit, a press on 1×, 2× or 3×, or on “General”, no longer deletes a
  finished download at once. If it is past that limit already, you are asked first: which one or how many, and how
  much. The same in “Category, tags, limits”.
- Enter no longer presses “Delete” where the files could not be brought back. Press the button itself.
- If the VPN drops while BoltTorrent is busy with a long command, seeding through it stops at once, not after that
  command.
- Classic: the menu of a torrent closes when that torrent leaves the list.
- With thousands of torrents selected, the question before removing them opens at once.
- Classic: a click on “#” sorts by the queue again. After another column it left the order of that column.
- A .torrent or a link opened while the awards or the command palette is open shows its dialog on top. It opened
  behind them, and Enter started the download unseen.
- A torrent that was complete is never downloaded again unless you say so. When its files are not found, it stands and
  says which folder it looked in, and nothing is created there. Checking the files no longer downloads the missing
  ones: point the torrent at the folder the files are in, put them back and check again, or press “Download again”,
  which asks once more. The same holds for torrents brought over from qBittorrent, also for those with only some files
  chosen.
- When a check finds other files under the names of a complete torrent, the torrent is paused and shows what was
  found. A few damaged pieces are repaired as before.
- Torrents added before 2.5.0 whose names were read wrongly find their files again. If the files lie under the
  torrent's UTF-8 names, BoltTorrent takes those names at the next start and checks the files. Nothing on the disk is
  renamed or moved. Unfinished files that 2.6.0 made under the wrong names stay where they are, and the torrent's log
  says where, so you can delete them.
- “Use existing folder…” accepts the folder the torrent already has when the files in it have other names than the
  list shows.
- Files that qBittorrent saved with “_” in place of letters it could not read are found under those names, both in
  the import from qBittorrent and in torrents already in the list.

## 2.6.0 — 2026-12-22

![BoltTorrent 2.6: a window on your server](docs/media/releases/2.6.0/cover.png)

**A window on your server.** [What is new, in pictures](docs/releases/2.6.0.md)

### Remote qBittorrent

- A qBittorrent on another computer, such as a server, a NAS or a seedbox, now has a page in BoltTorrent. Enter the
  address of its Web UI, the user name and password (or an API key), and see its torrents with progress and speeds,
  their files, trackers and peers. Add magnet links and .torrent files, start, stop, check and remove torrents, set
  limits, categories and tags. Open it from File → Remote qBittorrent…, Settings → Access or the command palette.
  Your own torrents stay on their page, and no action there touches them. Saved passwords are encrypted, and a
  self-signed certificate is accepted only after you have seen it and agreed.
- On the page of a qBittorrent on another computer, a torrent that reached its share limit says Limit reached, and the
  hint shows the numbers. qBittorrent does not say what stopped the others, and the hint tells you so. If BoltTorrent
  runs there, you see the exact cause.

### Adding and files

- Rename files and folders in the add dialog before the download starts: use the pencil beside a name, “Rename…” in
  its right-click menu, or F2. The files are saved under the new names from the start, and the arrow beside a changed
  name puts the torrent's own name back.
- The add dialog shows which files are already in the chosen folder. Those of another size are marked, because the
  download will overwrite them.
- When you rename a file in a torrent's Files tab, only the name before the extension is selected, so typing keeps
  the extension.
- You can delete some files of a torrent from the disk and keep seeding the rest. Right-click a file or a folder in
  the torrent's file list and choose “Delete from disk…”, or untick files and press the button that appears beside
  Apply. BoltTorrent asks first and says how much space this frees. The files go to the Recycle Bin (the Trash on a
  Mac) if Settings send removed files there. Pieces that a deleted file shares with the files you keep stay in a small
  hidden folder, so the rest of the torrent remains complete. Tick a deleted file to download it again.
  The Web API has it as `torrents/deleteFiles`.
- You can choose the ending of unfinished files: `.!qB` as before, or your own, such as `.part` or `.!bt`
  (Settings → Downloads, under “An ending on unfinished files”). The files you are downloading now are renamed too.
  The Web API has the ending as `bolttorrent_incomplete_files_ext`; `incomplete_files_ext` still turns it on and off.
- “Remember last download folder” is on by default. You can turn it off beside the folder in Add Torrent or Add Links,
  or in Settings → Downloads.

### Categories

- A category can have its own share limits (ratio, seeding time, inactive seeding time), the action at them, a folder
  for unfinished files, speed limits and tags. Open them with the gear beside the category in Settings → Downloads,
  or with “Options…” in Classic's sidebar. A torrent's own setting still wins over its category's.
- A category can take new torrents by their name or their files, such as “podcast” or *.mkv. When several categories
  match, the one higher in the list wins; the arrow beside a category moves it up.
- The add dialog picks the category whose name rules the torrent matches. You can still choose another one or none.
- A torrent's Options say when a share limit or the action at it comes from its category.

### Starting and checking

- A download with some of its files on the disk, and others missing or cut short, gets the missing pieces at once.
  Its files on the disk are checked in their turn while it goes on. Until then nothing is written over them, no peer
  is offered them, and the download does not count as finished. At a start, unfinished downloads go on the same way,
  without waiting for a check.
- Tablo and Classic say in the list and the details how much of a download still waits for its check, such as
  “1.9 GB waiting for check”, or how far that check is. “Check first” works for it too.
- A download with none of its files on the disk yet starts at once instead of waiting for a check.
  When only some files are there, the check reads only those. Files on a drive that is not connected,
  or in a folder BoltTorrent cannot open, are never taken as missing.
- Shorter background checks go first within each priority group, so more torrents can start seeding sooner.
  Checks you request still take priority.
- New option in Settings → Advanced → Checking files: “Seed at once, check each piece on its first upload”. Downloads
  with saved check data start seeding without reading their files, and each piece is checked before it is first sent.
  A damaged piece is never sent, and its torrent is checked again in full. Off by default; also in the Web API.
- “Mark as complete…” under More in the torrent menu, in Tablo and Classic, and in the command palette: a download
  whose files you copied in yourself starts seeding without a full check, keeping its category, tags and statistics.
  It asks first, and refuses when a chosen file is missing or has another size, naming the file. Each piece is then
  checked before it is first sent. The Web API has it as `torrents/setComplete`.

### Seeding

- “Read cache” in Settings → Advanced → Reading for upload is for seeding from a hard disk to many peers. BoltTorrent
  can read together the blocks a peer has already asked for, read ahead, or read the rest of a piece at once, and keeps
  what it read in memory (64 MB unless you change it). In our test with 32 peers a hard disk read the same data in 3 to
  6 seconds instead of 18; an SSD gained nothing you would notice, so it is off by default. Statistics shows how much
  was answered from memory. In the Web API, qBittorrent's `disk_cache` turns it on and sets the memory.
- “Rarest downloads first” in Settings → Connections decides who seeds when you keep more finished downloads than
  “Seed at once” allows. The places go to the downloads with the fewest seeds per downloading peer. BoltTorrent compares
  them again every 15 minutes, lets each one seed for at least 30, and gives away the place of one that uploaded nothing
  for half an hour. It asks the trackers for the numbers, so waiting downloads show their seeds and peers in the list
  too. Forced torrents keep running, and seeding through the VPN is not affected. Off by default. In the Web API:
  `bolttorrent_seed_rotation`, `bolttorrent_seed_rotation_interval` and `bolttorrent_seed_rotation_min_active`.
- Resuming a torrent that is past its share limit asks first, because it would stop again at once. You can seed it
  without a limit, change the limit or leave it stopped. Several selected torrents get one question, and the ones below
  their limits start without waiting for the answer. Force start asks the same way.

### The list and the log

- The list says why a torrent is stopped, in the same words in Tablo, Classic, the details and the web page: Paused,
  All paused, Session paused, Low disk space, Not all files or Limit reached. Point at it to read more. For a limit,
  the hint gives its numbers and the category it comes from, such as “ratio 3.00 of 3.00 (category “Series”)”.
- “Completed” now means one thing: the download is complete. Only the filters use the word, also in Tablo, where the
  filter was called “Done”. Classic's “Paused” filter is now “Stopped”, because it also holds torrents that reached
  their limit.
- The Journal tab of a torrent is now called Log and has two views. Highlights is what the tab showed before.
  Full log lists everything since BoltTorrent started: what the trackers and the DHT answered, which peers connected
  and why they left, refused bans, damaged pieces, checks and moved files. You can show only problems or errors,
  and copy the lines you pick or all of them. The list stays where you scrolled it while new lines arrive.
- A peer has a log of its own: choose “Log of this peer” in its menu on the Peers tab, or click its address in the
  full log. “Any port” adds its other connections, and the “Full log” button leads back.
- “Search DHT now” under More in the torrent menu, and in the command palette, asks the DHT for a download's peers
  without waiting for the next search, then says how many it found and how many are new. A torrent can be searched
  for again after 20 seconds. The command is not offered for private torrents and those in Air.
- Statistics shows how the DHT is doing: its state, nodes, buckets, searches and traffic, for downloads and Air apart.
- Classic and Tablo's table can show a Tracker status column: Working, Updating…, Not working, Not contacted yet or
  No trackers, with how many trackers work, such as “Working 1/3”. Sort by it to bring the torrents no tracker answers
  to the top. Its hint shows what each tracker said, the seeds and peers it counted and when it is asked next.
  In Tablo's rows, a running torrent says when no tracker works, and the tracker filter has “No tracker works”.
- The Trackers tab says “updating…” while BoltTorrent is waiting for a tracker's answer, and the Web API reports
  the torrent's tracker status as `updating` then.
- “Replace tracker address…” in the torrent menu changes the start of the tracker addresses of all selected
  torrents at once, for example from `http://` to `https://`, and keeps each torrent's own key. The list is saved once.
  The Web API has the same call, `torrents/replaceTrackers`.

### Settings and the app

- “Export settings…” in Settings → General puts your settings, categories, tags, RSS feeds and rules, the speed
  schedule, the Web UI options and the saved servers of Remote qBittorrent into one file. Tick Torrents for a full
  backup with the list and its .torrent files. Passwords stay out unless you tick them; they are written as plain
  text.
- “Import settings…” shows what a file would change before it changes anything. You choose which parts to take and say
  where folders of the other computer are on this one. Your present settings are saved to a file first. New torrents come
  in stopped, and those you have are not touched.
- “Quit BoltTorrent” closes the app when downloads finish and leaves the computer on. You have a minute to cancel.
  It applies once, in both Tablo and Classic.
- Mac downloads are smaller. Choose Apple silicon or Intel to get just the version for your Mac.

### Moving from qBittorrent

- The qBittorrent import brings over each category's share limits, the action at them, its folder for unfinished
  files, and automatic management. Torrents whose limits were “Default” there follow their category. A category that
  removed torrents at its limits stops them instead, and the import summary says so.
- Importing from qBittorrent keeps the pieces qBittorrent already had of an unfinished torrent, so they are not
  downloaded again. They are saved at once, even before downloading starts, and a restart does not lose them. A
  sample of them is checked first, and the whole torrent if one does not match or a file is missing.
- Importing from qBittorrent now recognises complete torrents with a packed piece map, including the last partial byte.
  Those torrents can use the shorter sample check when their files are in place.

### Web API

- The Web API's torrent list has `stop_reason` beside qBittorrent's `state`: one word for why a torrent is stopped, such
  as `limit`, `user` or `low_disk`.
- The Web API now reports the status, working count and message for each torrent's trackers in the torrent list.
- The Web API's torrent list says how many bytes of a running download are on the disk and not checked yet
  (`bolttorrent_unchecked`) and how far their check is (`bolttorrent_unchecked_progress`, from 0 to 1, or null while
  it waits). The built-in web page shows both beside the state.
- In the Web API, `log/main` takes `hash` and `peer` and answers with the log of that torrent, or of that peer:
  trackers, the DHT, connections and why they ended, bans, damaged pieces, checks and moved files. The log keeps
  tracker names only, never their keys. Without the two parameters the call answers as before.
- The Web API has `torrents/searchDht`: it asks the DHT for the peers of public downloads at once, without announcing
  to their trackers, and the torrent's log then says how many peers it found. Private torrents and those in Air are
  refused with the reason. The web page has a “Search DHT” button, and `transfer/info` and `sync/maindata` describe the
  DHT in `bolt_dht`.
- The Web API's createCategory and editCategory take qBittorrent's fields for a category's share limits, the action
  at them and its folder for unfinished files. torrents/categories and sync/maindata return them.
- The Web API exports and imports the settings with `app/exportSettings` and `app/importSettings`, with a preview too.
- The Web API's `torrents/trackers` gives full tracker addresses, as qBittorrent does, so a script can send them
  back to `editTracker` and `removeTrackers`. The window, the logs and the built-in web page still hide the keys.
- The Web API accepts full tracker addresses for edits and removals. When two trackers share a masked address,
  it asks for the full address before making a change.

### Fixed

- Labels, numbers and buttons no longer lose their ends or lie over each other in a small window with large text.
  This was wrong in the tiles, a torrent's details, its peers, Statistics, awards, Classic's file list and the add dialogs.
  A line that has no room now wraps or gives way to a shorter one. On a Mac the smallest window grows with the text size.
- Number fields in Settings now grow to fit longer units, leaving room for the value and the cursor.
- Classic and the Web API leave torrents that are still opening or checking out of Completed.
  Unknown progress at startup appears as a dash. The Russian labels distinguish opening the list from downloading.
- You can drag the scrollbar in Classic and Tablo, even in lists with thousands of torrents.
  Click above or below the thumb to move one page.
- Before reading a block queued for upload, BoltTorrent checks that the piece is still marked as available.
- In Classic, “Add an HTTP source…” under a torrent's trackers now opens the HTTP sources tab.
- With less motion on, the arrow keys work in the list again after you close a question or another dialog.
- On a narrow screen the Web UI keeps each number in the status bar beside its unit, and a wide table of files
  scrolls by itself instead of stretching the page.
- On a Mac, a torrent of a few hundred files, or a long list of them, no longer fails with "Too many open files":
  BoltTorrent now asks macOS for room for as many open files as it allows, instead of the 256 an app starts with.
- On macOS, the Dock icon now shows a bright yellow bolt against the dark background in Dark Mode.

## 2.5.0 — 2026-12-21

### New

- A torrent's file list can be ordered by name, progress, priority, size or what is left: click a column's name in
  Classic (again to reverse), or choose it above the list in Tablo with ↑↓ beside it. Folders come first with their
  totals, the files of each folder are ordered among themselves, and the order is remembered. Lines whose progress
  changes do not jump under the pointer. Classic's file list gets a **Left** column, and its header stays in view
  while the list scrolls.
- A torrent's comment in its details can be selected and copied, and its web links open in the browser with a
  click. Its right-click menu copies the whole comment, or opens or copies the link under the pointer. Classic
  shows the comment in full under the facts instead of one cut line, and a very long comment shows its start with
  **Show all**.
- Add Torrent and Add Links remember the last download folder you chose, even after a restart. Category folders and automatic management still take priority.
- Clear one entry or the whole journal in Events or on a torrent’s Journal tab. When searching Events, you can clear just the matches. Cleared entries only leave the list: the charts, Health, What to fix and Awards still count them, and Undo in the note brings them back. The bin of an entry shows when the pointer is over it.
- New in Settings → Downloads: "Move finished files to their folder one by one". With a folder for unfinished
  downloads set, each file goes to the download's folder as soon as it is complete and checked, and the rest keeps
  downloading. With a folder for completed downloads set, the files go straight there. Off by default. When the
  download's folder or category changes, the moved files go along. If another program keeps a file's old copy open,
  BoltTorrent says so in the download's details and in the events, with the path, and deletes it once it can
  ("Check again" tries at once); the other files keep moving meanwhile. If you remove the download from the list
  meanwhile, the old copy still goes once it can, also after a restart, when the moved file is in its place or was
  deleted with the download; when the old copy is all that is left of the file, it goes the way the download's
  files go (into the Recycle Bin if that is your choice). If it has to stay, the events say where it is.
- Files you pick later in a download that is already in its folder download in the folder for unfinished downloads,
  when one is set, and join the others once the download is complete. The files it already has stay where they
  are: nothing is copied back.
- A long start says what it is doing and how far it got: the title bar (with a bar), Classic's status bar and the tray icon say "Opening the network", then "Loading torrents 1250 / 3163 · 39%", then "Checking torrents 12 / 40", also once downloads already seed. Their tooltip tells the time left, the torrent it is at, and how many torrents wait to load, wait for their check, are being checked, are ready and are seeding. Where Classic's status bar is short of room, its other parts step aside first, then the words of the start (the numbers "1250 / 3163" stay, the words go to the tooltip), and the free space stays in view at its right edge. The Web API gives the same as `bolt_startup` in `transfer/info` and `sync/maindata`, and the built-in Web UI shows it in its status bar.
- While a big list loads at a start, a download not loaded yet says "Waiting to load" instead of "Waiting for network" with nothing done: its progress and its pause stay as they were, and its row in Tablo reads "waiting to load · 378 MB of 922 MB", and Classic's Time left column and its details show a dash, not the ∞ of a download that stands for want of speed (so does one waiting for the network). The Web API shows it as `checkingResumeData`, like qBittorrent, and `bolttorrent_waits` tells it (`"load"`) from one waiting for its check (`"check"`).
- Checks wait their turn in a line you can see: a torrent waiting for its check says "Waiting for check" (`checkingResumeData` in the Web API), the ones you add, recheck or start are checked first, then the ones you seed through the VPN, then the downloads with saved check data, and "Check first" in a torrent's menu, in the command palette or `torrents/checkFirst` in the Web API moves one up. How many are checked at once is a setting (Settings → Advanced → Checking files, 1 to 4, and `max_active_checking_torrents` in the Web API, which now says the real number). It counts downloads and seeding through the VPN together, rechecks of several torrents included: with 1, the torrents are checked one by one, which spares hard disks. A folder you point a torrent at with **Use existing folder…** is read at once, and the other checks wait for it.
- "Check every download again when it completes" no longer skips a download whose files are being moved at that
  moment: the check runs once they are in their folder.
- While a torrent's files are checked, its file list shows where the check is, in both looks: the file being read
  has a **checking** mark and how much of it was read, the files the check has not come to say **waiting**, and
  those it went past show what it found (all here, a part with its percent, or **unreadable**).
  A folder says **checking** while the check reads one of its files and **waiting** till it comes to them, and
  shows its percent once the check went past them all.
  The details name the file being read and how far into it, "Checking · Episode 3.mkv, 1.2 GB of 4.0 GB"; a quick
  check of the progress saved last time says "quick check" and counts the pieces it reads. A download waiting for
  its turn says "waiting for check · in the line of checks", with an icon of its own (a magnifier over a list, not the
  clock of a queued download) and a dash instead of a percent, of what
  it has and of the time left, in the list and the details; every file says **waiting** (its check reads them all)
  and the piece map waits for the check instead of showing none. One whose check you paused says "check paused ·
  starts over when resumed" (in Classic's Status column too), with dashes as well, and its files keep what the
  check had found; the progress on the taskbar button (on the Dock icon on a Mac) leaves it out. A state cut
  short in Classic's narrow Status column shows in full under the pointer. That column is a little wider by default,
  so "Waiting for check" and "Waiting to load" read whole in it.
- The add dialog asks for the name of the download's folder, in both looks: **Folder name** under the folder, filled
  in with the torrent's name, and under it the path the files will go to. Give it another name and the download gets
  its folder under that name and keeps it when it is moved by hand, by its category or into the folder for completed
  downloads; removed with its files, that folder goes too once it is empty. Files already there under that name are
  not downloaded again. A name Windows would not take (a dot at the end, `\ / : * ? " < > |`, CON, NUL, COM1…) turns
  the box red with the reason, and **Download** waits; the same rules hold on a Mac, so the folder can go to a
  Windows drive later. For a magnet link the box shows once its file list has arrived. Where the files go straight
  into the chosen folder (a single file with the layout **Original**, or **Don't create subfolder**), there is no box.
- New in Settings → Privacy: **Use the system proxy (HTTP_PROXY, HTTPS_PROXY)**, off by default. Turned on, trackers,
  .torrent links, RSS, search, search plugins and updates go through the proxy those variables set for all
  programs; links to this computer still go straight. A SOCKS5 proxy in the settings comes first for trackers and
  links, and seeding through the VPN never uses it. In the Web API it is `bolttorrent_use_system_proxy` of
  `app/preferences`.
- **Use existing folder…** points a torrent at a folder that already holds its files, maybe under another name, for
  instance after you moved them by hand. It is in a torrent's menu (under **More** for a download), in Classic's
  **Torrent** menu, in the command palette, in the details under **Options → Where the files are** and on the "files
  are missing" card. The files stay where they are: BoltTorrent reads them there and checks every piece against the
  torrent, writes nothing in that folder and leaves the old one alone. Before it asks, it tells how many files are
  there with their names and sizes; after the check, how many were checked by their hashes, only in part, could not
  be read or are missing. All of them found, the torrent goes on from there (a complete download seeds). A part
  found, a download waits on pause with **Download the rest here**. Nothing found, nothing changes. A folder chosen
  this way is not moved by the folder for completed downloads, by a category or by automatic management;
  **Move files…** still moves the files.
- Torrents brought over from qBittorrent without their files are listed under **Moving from qBittorrent**, each
  with **Use existing folder…**. When exactly one folder beside theirs holds all their files under the same names
  and sizes (renamed by hand, say), it is offered as **Use "…"…**: it is taken only once you agree and every piece
  there has been read and checked. Such a torrent is no longer taken as checked on qBittorrent's word.
- Web API: `torrents/setContentPath` (`hash`, `path`) points a torrent at a folder that already holds its files,
  maybe under another name. Nothing is moved: the files there are checked against the torrent by reading only, and
  the answer says what was found (`files`, `found`, `verified`, `missing` and so on, with a `summary`). Nothing of
  it found, it is refused and stays where it was. A download that found only a part of its files waits for
  `torrents/downloadRest` to download the rest there. `torrents/setLocation` still moves the files.

### Fixed

- A torrent whose names are in an old encoding with their UTF-8 copy beside them (`name.utf-8`, `path.utf-8`,
  which uTorrent, Tixati and libtorrent write) shows its real names and downloads into a folder of its real name:
  "… - ТВ3", not "… - าย3". Its comment and the program that made it come from their UTF-8 copies too. Torrents
  already in the list keep the names their files have on disk: nothing is renamed.
- The path a program run when a download is added or finished gets (`%F`, `%R`) names a download's own folder once:
  it was "…\Name\Name" before.
- The Web API gives a download's save path, content path, root path and file names by the folder it is really in,
  as qBittorrent does: one put straight into a folder that happens to have the torrent's name has no folder of its
  own there, and a single file in a subfolder is "Subfolder/File".
- A download brought over from qBittorrent whose folder was renamed there keeps that folder as its own: moved by
  hand, by its category or when it completes, its files stay together in a folder of that name instead of landing
  loose in the new place, and removed with its files, the folder goes too once it is empty.
- Air's "Set location…" (now **Use existing folder…**) names the new folder only once every piece of the files there
  has been read and checked, and nothing in that folder is written; with a file broken or missing there, Air keeps
  seeding from the old folder. Before, the new folder was written first and checked after.
- A big list of downloads loads faster at a start, several times faster for downloads of many files: each folder of a download is read once, instead of asking the disk about every file three or four times.
- While a big list of downloads loads, the window and the Web API no longer freeze on the first second of the start, and seeding through the VPN starts first instead of waiting for every download.
- With a big list of downloads, the downloads' network, the Web UI and seeding start within seconds of a start, not after the whole list is loaded: the list goes in a few dozen at a time, the ones that can seed at once first, and the window and every command answer in between. Starting, force starting, rechecking or "Check first" on a download not loaded yet loads it at once; a pause or a removal is kept and the load follows it.
- After a network setting changes (port, adapter, proxy, encryption, DHT and so on), or seeding through the VPN reconnects, torrents already checked since BoltTorrent started seed again at once: they are no longer read from the disk again or put behind the downloads that need a full check. A recheck still reads every piece.
- A Web API client that changes several network settings at once (port, DHT, encryption, proxy and so on) restarts the download session once, not once for each of them: every restart loads the whole list again.
- A check of the files that is paused and started again counts from the start: its percent no longer jumps ahead
  and stands at 100 % long before the check ends.
- While the files are checked, a torrent's file list no longer shows every file as complete (or as empty) before
  the check has read it: a file shows what the check has found of it so far.
- While the files are checked, the Web API says how far the check has read: `progress`, `completed` and
  `amount_left` of `torrents/info` no longer show a downloaded torrent as complete (or the others as empty) before
  the check has read it, and one waiting for its check has 0 there. In `torrents/files` a file's `progress` is what
  the check has found whole of it so far, and `bolttorrent_check` says where the check is with it: `waiting`,
  `checking`, `checked` or `unreadable`. A download whose check was paused midway has 0 there too and is
  `stoppedDL` (its check reads every file again when it is resumed), with `bolttorrent_check_paused` set.
- The built-in Web UI says "Waiting for check" with a dash instead of a percent for a download waiting for its
  check, and "Check paused" with a dash for one whose check was paused midway, draws the bar of a check in amber,
  shows no time left while the files are checked, has a **Checking** filter, and in a download's files shows where
  the check is with each: **waiting**, **checking**, **unreadable**.
- A link from an RSS feed or a search result that hides letters which show nothing or turn the text round, or
  that is longer than 2,048 characters, is no longer opened in the browser: it could look like another address.
- Saving the list of downloads, the settings or BoltTorrent's other files no longer fails now and then with "Access is
  denied" while another program reads the file, such as the antivirus checking the copy saved a moment before. A
  command given right after another one (stop, start, from the window or the Web API) could fail with it.
- A .torrent link of an indexer on this computer (Jackett, Prowlarr) is fetched directly also when a proxy for all
  programs is set in the HTTP_PROXY variable: through that proxy the download could break off or never reach the
  indexer.
- BoltTorrent no longer goes through a proxy that the HTTP_PROXY or HTTPS_PROXY variable sets for all programs:
  trackers, .torrent links, RSS, search, search plugins and updates go straight out, the same way as the peers of
  the download, as in qBittorrent. Before, they went through that proxy while the peers went around it. A SOCKS5
  proxy in BoltTorrent's settings works as before, and **Use the system proxy** in Settings → Privacy brings the old
  way back.
- Creating a torrent no longer fails now and then with "Access is denied" while another program looks at the new
  .torrent file, such as the antivirus or a Web API client waiting for it.
- The percent on a progress bar in Classic's list reads at every share, in the light and the dark theme: where the
  end of the bar's colour runs under the digits, the digits on the colour turn dark or white to suit it (dark on the
  yellow of a check) and those on the empty part keep the colour of the text. It was white with a thin rim and hard
  to read.
- In Tablo's narrow details panel the words "After download, seed up to" no longer break in the middle of a word or
  stand one word to a line: where they do not fit beside the 1× 2× 3× ∞ buttons, they stand on a line above them.
- The state under a torrent's name in Tablo's details panel is no longer cut short in a narrow panel ("Waiting for
  check · in the line of ch…"): where one line is too short, what follows the state's word goes to a second line
  under it.
- In Tablo's narrow details panel the names in a torrent's file list are no longer cut to a letter or two ("01.
  S…"): a file's or a folder's name has the whole width of its line, and its size and how far it is (under the
  pointer, its priority and Play) stand on a line under it. The file the check reads keeps its **checking** mark
  and percent there, the files it has not come to say **waiting**.

### Licence

- BoltTorrent is now under the GNU GPL, version 3 or later. You can still use, change and share it; a changed version shared with others has to stay open, with its source code, and carry its own name. Versions up to 2.4.1 stay under Apache 2.0.

## 2.4.1 — 2026-12-19

![BoltTorrent 2.4.1: fresh parts](docs/media/releases/2.4.1/cover.png)

**Fresh parts.** [What is new, in pictures](docs/releases/2.4.1.md)

### Fixed

- On Windows uTP no longer stops until the next start when one peer goes away or sends too large a packet.
- Libraries with published security problems are replaced with fixed versions: `serde_json` 1.0.157, `url`
  2.5.9 and `ringbuf` 0.5.2. Withdrawn versions of `serde` and `pin-project-lite` are gone too.

## 2.4.0 — 2026-12-19

![BoltTorrent 2.4: torrents that grow](docs/media/releases/2.4.0/cover.png)

**Torrents that grow.** [What is new, in pictures](docs/releases/2.4.0.md)

### New

- Statistics can show only what you sent or only what you received: one switch changes the whole page and
  the CSV. There is a new Today by the hour, and a running total beside the period before.
- The speed chart can show 30 minutes, 3 or 12 hours, a day, a week or a month: press the time on the tile.
  The history survives a restart. A torrent's details show its upload over a week and a month.
- The table is new: torrents grouped by state with totals, progress and copies as bars, a chart of the last
  24 hours, and columns you can choose, move and resize.
- Copy milestones no longer end at 50×. A torrent grows from Sprout to Tree, Grove, Forest and Taiga, and
  its details show what comes next and roughly when.
- 24 new awards, 14 of them secret, each with its own animated trophy. Secrets now give a hint. The awards
  window and the trophies are much larger, and a trophy no longer blinks when its animation ends.
- Refreshed the artwork and animations for all 64 awards. Medals, cups and magnets are easier to tell apart by tier.
- What is wrong can be hidden: each line of "What to fix" has "Hide", and hidden ones can be brought back.

### Easier

- Settings take nearly the whole window and are easier to read: larger text and more room between the groups.
  "On this page" on the right shows where you are and takes you to a group. In Appearance the preview stands
  there.
- Tabs of the title bar can be dragged into another order again.
- Nothing you pick gets a frame round it any more: it lies on a stronger ground.
- The menu of a torrent is shorter: queue, copying and rare commands are one press further. If the details
  are open already, it offers them in a window of their own.
- The Pause button shows the speed it stops. The rocket opens speed limits and tells in amber what holds the
  speed.
- A magnet link can be downloaded without waiting for its file list.
- Ctrl+P finds settings and opens them in place.
- "Create .torrent" asks only for what is needed, and a torrent without trackers is no longer private by
  default. The add dialog also leads to sharing your own files.
- The details and the rows no longer repeat themselves, and the status bar shows the free space on the disk.

### On a Mac

- On a Mac the window has the system's own font and sizes, with one bar on top instead of two.

## 2.3.0 — 2026-12-17

BoltTorrent is an ordinary torrent client first: seeding through a VPN is now an extra for those who
publish torrents of their own. Please update from 2.2.0: it kept the processor busy all the time.

- BoltTorrent no longer takes about two processor cores while it seeds or waits, as 2.2.0 did.
- BoltTorrent runs on a Mac too: macOS 13 or later, Apple silicon and Intel, with the menu bar, the Dock
  and shortcuts with ⌘.
- Downloads and seeds stand in one list. Two tabs, as before, are a choice in **Settings → Layout** while
  seeding through a VPN is on.
- Seeding through a VPN (Air) is turned on in **Settings → Network**. Until then nothing in the window
  speaks of it. If you have used it, it stays on with everything as it was.
- "Intake" is no more: its tab is called "Downloads", and its network is simply the regular one. Your
  torrents, folders and settings stay.
- A torrent you have just created can be seeded at once on the regular network, from where its files are.
- Without seeding through a VPN, Statistics show what was sent and received, without a split by network.
- Classic is rebuilt. Torrents can be shown in groups: by status, category, tracker, folder or day added,
  and a group folds with a click.
- Classic has many more columns, and the table can scroll sideways instead of hiding them. The sorting,
  the columns and the groups are kept.
- In Classic, categories and tags are made, renamed and removed right in the sidebar; drag torrents onto
  one to file them. The sidebar also filters by tag, by folder, and by active or stalled torrents.
- The search understands conditions in both looks: `size:>1gb`, `ratio:<1`, `added:<7d`, `tag:linux`, and
  a minus before a word to exclude it. In Classic the button in the search box lists them.
- Select several torrents in Classic, and the panel below sums them up, with buttons for all of them.
- The buttons of Classic's toolbar are yours to choose: right-click the toolbar. What a double click does
  is a choice too, for downloads and for finished torrents apart.

## 2.2.0 — 2026-12-17

Please update from 2.1.0: its updater could leave the program folder to be deleted at the next sign-in.

- Updates are safe: they never delete the installed program, wait until files are moved, and start
  BoltTorrent again if something goes wrong.
- A tracker can no longer learn, through its certificate, the address that Air or a proxy hides. A
  tracker whose certificate chain is incomplete is refused.
- Torrents come over from qBittorrent with their folders, trackers, categories, limits and counters
  (**Settings → Downloads**, or the line over an empty Intake).
- Air's VPN adapter is picked from a list in **Settings → Network** and changes without a restart.
- Files you deleted or moved by hand are not downloaded again by themselves; the torrent says what is
  missing.
- Skipped files take no disk space, and finished files open in other programs while they seed.
- Finished downloads reach their folder even after a restart or a missing drive. While files are moved,
  the download says so, shows how far it is, and the computer does not go to sleep.
- Removing with files tells what could not be deleted, and never deletes for good without asking.
- Before a seeding limit deletes downloads that have already reached it, BoltTorrent asks, and can apply
  it only from now on. "Resume all" leaves finished downloads and their limits alone.
- A download no longer stays at 99% after a pause, connections hold longer, slow web seeds work, and a
  crafted magnet link or .torrent cannot take the program down.
- Several magnet links are looked up at once, so a dead one no longer holds up the rest.
- The blocklist loads even if the network comes up late, is refreshed daily and reads eMule lists.
- After sleep, torrents find their peers again at once.
- The time the computer was asleep no longer counts toward seeding limits.
- Windows warns a minute before sleep or shutdown after downloads, with a Cancel button.
- Lists with thousands of torrents, files, peers and articles stay quick, and long lists start several
  times faster. In the add dialog the wheel over a long file list moves only the list.
- The lock covers every window and stays after a restart. Panel windows go to the tray and come back
  with the main one.
- RSS rules without feeds take nothing, failed downloads are tried again, and the same torrent is never
  taken twice.
- Web UI: works behind an HTTPS proxy, uses far less traffic, survives a wrong port or certificate, and
  saving one setting in a qBittorrent client no longer changes others.
- Settings say "Saved" only once it is saved, quick changes do not undo each other, and a damaged
  settings file no longer resets everything.
- Categories can be renamed. Adding several torrents shows "1 of 20" and offers "Cancel all".
- Removing a tracker or a category can be undone. Errors from the engine are explained in Russian too.
- One broken search plugin no longer stops the others, and Python from the Microsoft Store is found.

## 2.1.0 — 2026-12-16

The first release on GitHub.

- Two networks in one client: Air seeds your own files only through the adapter you choose, with a
  kill switch, and Intake downloads on your regular connection.
- Automatic updates: BoltTorrent finds new versions on GitHub, checks their signature and installs them
  when you quit or while it sits in the tray. You can have it only tell you, or never check.
- Two looks, Tablo and Classic, each light and dark, in English and Russian.
- What qBittorrent 5.3.1 can do, including its Web UI and WebAPI: VueTorrent, Sonarr, Radarr and phone
  apps connect as they would to qBittorrent.
- Search across Torznab indexers and search plugins, RSS with download rules, watch folders, speed
  limits on a schedule.
- Statistics, awards, the Air health window and the What to fix list with a button for each problem.
- An installer for your user only, without administrator rights, and a portable zip.
