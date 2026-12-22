# Releasing BoltTorrent

For maintainers. A release is a tag; GitHub Actions builds it, signs it and leaves a draft; pressing
**Publish release** sends it to everyone who has BoltTorrent installed.

## A new version, step by step

1. What changes for the user stands at the top of [CHANGELOG.md](../CHANGELOG.md) under `## Next` and of
   [CHANGELOG.ru.md](../CHANGELOG.ru.md) under `## Дальше`, written in the commits that made the changes. Plain
   words, one change per `- ` item: the app shows this list before it installs the version. Read it through once more,
   group the items under `###` headings, put the cover and the link to the story over them.
2. Make the story of the version and its pictures (next section).
3. `tools\release.ps1 -Version 2.2.0` gives `Next` its number and date, sets the version, refreshes `Cargo.lock` and the
   third-party notices, runs the tests and commits. Without the story it stops.
4. Send the version with its tag. `release.ps1` says which of the two ways is yours:

   - a checkout with `tools\publish.ps1` (the maintainer's working repository, which also holds files and
     words that stay private): `tools\publish.ps1` writes every commit of `main` again without them, with the
     same messages and dates, as the branch `public`, and tags the version's commit `BoltTorrent X.Y.Z`. Look at
     what it added, then `tools\publish.ps1 -Push`. The same `main` always gives the same commits, so GitHub
     only gets new ones on top. The version's commit ends with `Fixes #N` for every issue done in it
     (`tools/github_tasks.py trailers`), so GitHub closes those issues; people from outside need no
     `Co-authored-by:`, their own commits are in the history under their names.
     **Never tag or push the working branch itself**: a tag takes its whole history along, and that
     cannot be taken back;
   - any other checkout, such as a fork:

     ```powershell
     git tag v2.2.0
     git push origin main v2.2.0
     ```

5. The [Release workflow](../.github/workflows/release.yml) checks that the tag, the crates and the
   changelogs agree, runs the tests on Windows and on a Mac, builds and packs both, signs, checks the signature with the keys
   built into the app, and makes a **draft** release. If a job fails for a reason outside the code,
   press **Re-run failed jobs**: what is built already stays.
6. Open the draft, try `bolttorrent-setup.exe` from it (and each `.dmg` on a matching Mac), press **Publish release**. Keep **Set as the latest
   release** on: installed copies look only at the latest one.
7. `py -3.12 -I -X utf8 tools/github_tasks.py released 2.2.0 --quiet`: every issue done in the version gets the status
   Done, every pull request it carries is closed, the milestone "Next release" becomes "2.2.0", and a new
   "Next release" takes what is still in work.

Between releases, issues and pull requests move with the same script: `take N` when work on them starts (In progress),
`ready N` when the change is in the code (In review). `list` shows where everything stands. Labels come from the form's
answers and from the changed files (the [Labels workflow](../.github/workflows/labels.yml) runs `label N` on everything
new); `label N --add "area: window"` adds what they could not tell. The table of labels is `LABELS` in the script, and
`labels` gives it to GitHub. With `--quiet` they only mark
the task, and that is how they are used since 2026-12-22. When a note is wanted (`--note-file`, or `released … --notes
notes.json` with `{"12": "…"}`, where `{url}` becomes the release link), it is written for that one issue or pull request:
the script refuses a very short note, one that repeats an earlier note, and one that fails the unslop lint (its path in `UNSLOP_LINT`; `--no-lint` for a note written without it).

Published files never change. If something is wrong with a version, release the next one: an app
never goes back to a lower version by itself.

## The story of a version and its pictures

Every version has its own, in English: `docs/releases/<version>.md`. The release page is made of it
(`tools\release-notes.ps1`, which the workflow runs), with all the changes folded below and then the files. Keep it short: what
is new should be seen in about two screens.

- **Cover.** A wide, low drawing for this version alone, with a motif from its main feature; never the last one again. 2.4.0,
  where torrents got ranks from Sprout to Taiga, has a speed chart that grows into a forest.
- **Features.** A grid of two in a row, six to eight in all: a picture, the name in bold, one or two sentences on what it is and
  where to find it. The rest goes into one line under the grid. What is written must be seen in the window or the code.
  `<!-- only here -->` … `<!-- /only here -->` keeps a paragraph off the release page.
- **Pictures.** `tools\release-art\<version>\media.psd1` lists what to photograph and film in the demo window;
  `cards.html` beside it lays the pictures out, one `<section class="card">` each. Start from the last version's two files:
  keep the way a card is written, make new cards. GitHub shows a card about 400 px wide, so show a small part of the window,
  close up.
- **Films.** The version's main feature, and any other one that a film explains better than a picture, is a film made of
  pieces (below): one to three in a version. The rest are pictures or short films of the window, where people see what to press.

```powershell
tools\release-media.ps1 -Version 2.5.0                        # photographs, films, draws: docs\media\releases\2.5.0
tools\release-media.ps1 -Version 2.5.0 -Reuse -Only cover     # draws again without photographing
tools\release-notes.ps1 -Version 2.5.0 -Out notes.md          # the release page as it will be
```

Nothing appears on screen. Look at every picture before committing. Films are WebP, a third of a GIF's weight. The pictures
and films of the window stay under 3 MB together, and a version with its films made of pieces under 6 MB. Pictures of the Mac's window come from a Mac (`tools/mac/shots.sh` with the version's `mac-views`).

### Films made of pieces

A torrent is made of pieces, and so are these films. They have a style in common, not a story. **No two of them may look like
one film with another feature put in**: each feature gets a scene thought up for it.

What they share:

- **The material.** Everything that happens, happens to tiles. A lemon tile is a piece that is here, an outline is one that is
  not, a white tile is on its way, a red one is being deleted or is wrong. Ink behind them, chalk words in Inter Display.
- **Calm.** Slow to start and slow to stop, one thing at a time. No flashes, shaking, explosions or bouncing. A small feature
  gets a small film.
- **Truth.** Names, numbers and buttons are the app's own, and what can be counted is right: 32 peers are 32 dots.
- **Small and round.** It is understood at 400 px from its last picture alone, lasts 5 to 7.5 seconds, and its end runs into its
  beginning. It weighs up to 2.5 MB; what costs most is a moving camera, because then every tile changes in every frame.

What is thought up anew each time: what the tiles build; where it is seen from, and whether the camera moves at all; the one
event; what else is in the picture (a card of the app, a window, a caption, nothing); the words and their place, if there are any.

To find the scene, say in one sentence what the pieces do that only this feature makes them do. If the sentence still works with
another feature's name in it, look for another scene. These are taken; a new film adds its line and repeats none:

| Film | The tiles are | Seen | What happens | Words |
|---|---|---|---|---|
| delete | four files on a table | from above at a slant, the camera draws back once | one file turns red and leaves, its place says how much is free | the app's question; two lines at the end |
| rename | the letters of a file's name | straight on, still | outlines regroup into the new name, then the download fills them | the ending and the per cent |
| remote | the torrents of another computer, in the dark | straight on, still | a window slides over them, lights what it covers and opens wide | the window's own |
| cache | a hard disk | from above, the disk turns and stops | one piece is read once and goes out to 32 peers | two lines under the arch of peers |
| category | piles on shelves | from the side, still | a torrent comes down on the pile whose rule its name fits | names and rules under the piles |

A film is a page of its own, `tools/release-art/<version>/<name>.film.html`. `film.css`, `film.js` and `pieces.js` in
`tools/release-art/films` (from a version's folder: `../films/`) give it the tiles, the words, the camera and the blur. The five
films there are samples: take code from them, never the scene. `release-media.ps1` draws a version's films with its pictures, and
`release.ps1` stops when it has none.

```powershell
py -3.12 tools\release-art\film.py 2.7.0\cache.film.html --at 0,1500,2500,4700      # moments on one sheet, and whether the loop closes
py -3.12 tools\release-art\film.py wall                                          # one picture of every film so far: is the new one its own?
py -3.12 tools\release-art\film.py 2.7.0 --out docs\media\releases\2.7.0           # the films of a version
```

The text of a published release can still be changed (`gh release edit v2.5.0 --notes-file notes.md`). When the pictures came after
the tag, give `-Ref` the commit that has them.

### The same story in the app

The window «What's new» shows the version's cover, three to six main things with a picture each, and every change by its
heading. Nothing is written twice for it: `bolttorrent-sign` reads

- both changelogs: the items under their `###` headings, in the window's language;
- `docs/releases/X.Y.Z.md`: the cover, and of each cell of the table the picture, the name in bold and the words after it;
- `docs/releases/X.Y.Z.ru.md`: which of these are the main things, in what order, and their Russian names and words.
  Start from the last version's file. `release.ps1` stops without it;
- the pictures themselves, for their measures and SHA-256. The app fetches them from the version's tag, so they have to be
  committed before it.

`release.ps1` writes the result into `crates/bolttorrent_services/src/update/news.json`, which the program carries: it can
always tell what it brought, offline too. The same news go into the signed file, with those of the versions before (six at
most, 128 KB), so whoever skipped some reads of them as well. After a later correction of a text or a picture run it again:

```powershell
cargo run -p bolttorrent-services --bin bolttorrent-sign -- news --version 2.7.0 --out crates/bolttorrent_services/src/update/news.json
```

## How the app updates itself

- BoltTorrent reads `releases/latest/download/bolttorrent-update.json` 40 seconds after it starts and then
  every 12 hours, over the regular network. Nothing is sent but the request itself.
- That file holds the version, the size and SHA-256 of the Windows installer and of the Mac's two archives, and the news,
  with an **Ed25519 signature** over them. The public key is built into the app
  (`PUBLIC_KEYS` in `crates/bolttorrent_services/src/update/manifest.rs`). A file without a right
  signature, for another product or with a version that is not newer is refused.
- The apps from 2.1 to 2.6 read the same file: `setup` and `notes` stay in it, and it stays under 256 KB. A release without
  a part for a Mac is no new version to a Mac.
- The file for this computer is downloaded into `updates` of the data folder, and its size and SHA-256 are checked.
- What happens without a click is the user's choice in **Settings → General → Updates**: install, only
  tell, or never check. Installing by itself means: when BoltTorrent quits, at the next start before the window shows,
  or after a while out of sight with nothing downloading. A portable copy only tells.

**On Windows** the file is `bolttorrent-setup.exe`, checked again right before it runs. `--update` unpacks and checks the files
while BoltTorrent is still open and says so (`updates\result.staged`); then BoltTorrent quits, the files change places (the old ones
come back if anything fails), and it is started again. If there is no room, or the setup is damaged, BoltTorrent has not
even closed.

**On a Mac** the file is `bolttorrent-update-macos-arm64.tar.xz` or `…-x86_64.tar.xz`, by the Mac's processor and not by the app's:
an Intel copy on Apple silicon becomes a native one. It is unpacked beside the old app's place, on the same volume, and
its identifier, version, processor and signature are checked, all while BoltTorrent runs. When it has quit, the program
itself as a helper (`--finish-update`, `update/mac.rs`) exchanges the two folders in one step of the file system, opens the
new one and waits until it answers. One that does not start is exchanged back. `updates/helper.log` tells what it did.

macOS does not mind: tried on 27.3 in `/Applications`, without a prompt. Its **App Management** guards the apps of a
developer's team; for an app without one the system's log says "Unregistering bundle for protection". With a Developer ID
the helper belongs to the same team, which is allowed too. A copy that another user installed is left alone and says who can
update it. One that runs from the disk image, from Downloads or from the hidden copy macOS makes of a download
(App Translocation) offers to move into Applications.

## The Mac app

The `mac` job runs `tools/mac/build.sh --arch <arch> --dmg --sign -` for each processor. It publishes
`bolttorrent-macos-arm64.dmg` for Apple silicon and `bolttorrent-macos-x86_64.dmg` for Intel. Both names stay
the same across releases so the README can link to them under `releases/latest/download/`. With `--pack` it also
leaves `bolttorrent-update-macos-<arch>.tar.xz`, what the app itself downloads to update; an image would have to be mounted.
The job also joins the two programs into `bolttorrent-macos-universal.dmg` (`--universal --no-build`, no
third build): up to 2.5 that was the only Mac download, and links to it under `releases/latest/download/`
keep working. Before anything is uploaded, `tools/mac/launch-check.sh` starts the app of each processor's
image (the Intel one under Rosetta).

For a local build that runs on both processors, use `tools/mac/build.sh --universal --dmg`.

The window of the disk image is drawn by `tools/mac/dmg/draw.py` (run it after a change; the pictures are in the
repository) and laid out by `tools/mac/dmg/make.py`; both take the places from `layout.py`. A release has the English
words with the line about **Open Anyway**; `--lang ru` takes the Russian ones.
Finder finds the picture by a bookmark (`pBBk`) that macOS makes while the image is packed. An alias alone knows its volume by the
name, and with another BoltTorrent image open the window had no picture (2.5 and 2.6); `make.py` asks macOS about the finished
image and stops if the bookmark leads nowhere.

### What macOS remembers about the app

Folders, the local network and other things a person has allowed are kept with the app's «designated requirement». Up to
2.6 that was the checksum of one build, so after every new version macOS asked for everything again. Now a build signed ad hoc says
that it is known by its identifier (`-r='designated => identifier "dev.bolttorrent.app"'` in `build.sh`), and the next version answers
to it. The first start of 2.7 asks once more, the later ones do not. The key of saved passwords lies in the login keychain
under Apple's own tool `security` and does not depend on the signature.

Any program may call itself by that identifier. A certificate of the project's own closes that: put the secrets
`BOLTTORRENT_MAC_CERTIFICATE` and `BOLTTORRENT_MAC_CERTIFICATE_PASSWORD` into the repository and the `mac` job signs with it, otherwise it
signs ad hoc. It can be added later: what was allowed to the ad hoc versions stays allowed. It has to stay the same one from
then on. It is self-signed and changes nothing about **Open Anyway**. On a Mac:

```bash
umask 077
openssl rand -hex 24 > password.txt
/usr/bin/openssl req -x509 -newkey rsa:2048 -sha256 -nodes -days 7300 -subj "/CN=BoltTorrent" \
  -addext "basicConstraints=critical,CA:false" -addext "keyUsage=critical,digitalSignature" \
  -addext "extendedKeyUsage=critical,codeSigning" -keyout key.pem -out cert.pem
/usr/bin/openssl pkcs12 -export -inkey key.pem -in cert.pem -name BoltTorrent -out mac.p12 -passout "pass:$(cat password.txt)"
base64 -i mac.p12 | gh secret set BOLTTORRENT_MAC_CERTIFICATE
gh secret set BOLTTORRENT_MAC_CERTIFICATE_PASSWORD < password.txt
```

Keep `mac.p12` and its password where the signing key's copy is, and delete the rest.

The app is not notarized, so macOS stops its first start until the user presses **Open Anyway**. To end
that takes an Apple Developer ID: give its name to `--sign` (the hardened runtime and
`tools/mac/BoltTorrent.entitlements` are then switched on by the script), send the disk image through
`xcrun notarytool submit --wait` and fix the ticket to it with `xcrun stapler staple`.

## The signing key

The private key is **not in the repository**. The workflow takes it from the secret
`BOLTTORRENT_UPDATE_KEY`. Only its job `sign` gets the key, and that job runs nothing that was built or
downloaded: openssl signs what `bolttorrent-sign prepare` wrote in another job. Keep it that way when you
change the workflow, and pin every action to a commit.

```powershell
cargo run --release -p bolttorrent-services --bin bolttorrent-sign -- keygen C:\keys\update-signing.key
gh secret set BOLTTORRENT_UPDATE_KEY < C:\keys\update-signing.key     # in cmd or bash
```

Keep a copy somewhere safe and offline:

- **Lost**: installed copies cannot be updated any more; their users have to install a version with a
  new key by hand.
- **Leaked**: whoever has it and can also publish on the release page can send any program to every
  user. Release a version with a new key at once.

To change the key, add the new public key to `PUBLIC_KEYS` beside the old one and release that version
signed with the **old** key; sign the following ones with the new key, and remove the old one later.

## Trying an update without GitHub

`BOLTTORRENT_UPDATE_BASE=http://127.0.0.1:<port>` makes the app take updates from a folder on this
computer, laid out like GitHub's (`/releases/latest/download/bolttorrent-update.json`,
`/releases/download/v2.2.0/bolttorrent-setup.exe`). Only `127.0.0.1` is accepted, and the signature is
checked all the same. `tools\update-test.ps1` does the whole round in a folder of its own, off screen:
installs one version, serves a higher one and watches the first become the second. `tools\mac-update-test.ps1 -Key <file>` does
the same on a Mac over ssh, with a test app of its own identifier; `-All` in `/Applications` too.

## After the repository is created

- Settings → General: description, website, topics; upload the social preview
  (`docs/media/social-preview.png`, made by `tools\readme-media.ps1 -Only social`).
- Settings → Code security: switch on private vulnerability reporting ([SECURITY.md](../SECURITY.md)
  sends people there).
- Settings → Environments → **release** (the first release makes it; or add it yourself): tick
  **Required reviewers** with yourself, so no signature is made without your click, and put
  `BOLTTORRENT_UPDATE_KEY` into the environment's own secrets. A secret of the whole repository (Settings →
  Secrets and variables → Actions) works too, but any workflow in it can read that one.
