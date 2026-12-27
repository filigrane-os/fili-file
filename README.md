<p align="center">
  <img src="data/icons/hicolor/scalable/apps/fili-file.svg" alt="Casier logo" width="128">
</p>

<h1 align="center">Casier</h1>

<p align="center"><em>A fast, keyboard-first file manager for Wayland, small enough to forget it is running.</em></p>

<p align="center">
  <img src="docs/casier.gif" alt="Casier: list and grid views, preview, search, interactive path, rename, compress, light and dark themes, accents" width="760">
</p>

The program is `fili-file`; **Casier** is the name you see. Both commands do the same thing:

```
casier ~/Documents
fili-file ~/Documents
```

Written in Rust, with a Qt Quick interface compiled into a single binary. It belongs to
[Filigrane](https://github.com/filigrane-os/filigrane), a Void Linux + niri distribution, but it does not need it: it runs on any
Linux distribution with Qt 6 and a Wayland compositor.

## Why it exists

Filigrane is an operating system that tries to be forgotten: the browser, the AI agents and the containers get the memory
and the CPU, the system keeps out of the way. A file manager is the application you open all day, so it has to cost little,
open at once and stay out of the way too. Casier was written to be that, and to do things the usual file managers were not
built for: be driven by an assistant, send files to a nearby device in two clicks, and follow the look of the desktop
without a toolkit's theming layers.

## Philosophy

- **Keyboard first.** Everything has a shortcut and nothing needs the mouse. Typing in the list jumps to the name; `/` or
  `Ctrl+F` opens a fuzzy search over the folder and all its subfolders, with filters such as `type:image`, `size:>10M` or
  `modified:<7d`; `Ctrl+L` takes a path with fzf-style suggestions
  and jumps to folders you already visited, like zoxide. Shortcuts stay quiet while you type a name. The mouse works the way
  you expect too: drag and drop, rubber-band selection, tabs you can pull out into windows.
- **Controlled by an AI assistant, or a script.** Every window answers on a local socket: `fili-file ctl state` says
  where you are and what is selected, `fili-file ctl actions` lists every command with its shortcut and whether it is
  available, `fili-file ctl action copy` runs it, `ctl goto`, `ctl select` and `ctl show` move and select. The assistant sees
  the folder and the selection of the window you are looking at, and acts through the same commands as the menu, never by
  faking key presses.
- **Nearby.** Send files to a phone or another computer next to you the way AirDrop does: devices on the local network
  (LocalSend) and paired Bluetooth devices appear as targets, you drop files on them, and the files you receive land in a
  list. This part uses the optional `fili-share` program.
- **Modern, not heavy.** A GPU-rendered Qt Quick interface with inertial scrolling, tabs, live updates (inotify), quick look
  on Space, a preview panel, thumbnails, bulk rename and a task queue for copies, all in one native binary. No GTK, no
  Electron, no browser engine.
- **Themable down to the pixel.** Colors, fonts, sizes and radii are plain TOML, light and dark follow the desktop, and any
  freedesktop icon theme works. The defaults are one coherent look; you change only the lines you care about.

## Search filters

Words are matched fuzzily against the path; filters narrow the results, alone or with words. `report type:pdf size:>1M`

| Filter | Values |
| --- | --- |
| `type:` | `image`, `video`, `audio`, `text`, `doc`, `archive`, `folder`, or an extension (`type:rs`). Several are alternatives (`type:gif,jpg`); plurals and `type: video` work too. |
| `size:` | `>10M`, `<500k`, `>=1.5G`; without a sign, at least. Folders are left out. |
| `modified:` | `today`, `yesterday`, `week`, `month`, `year`, `<7d` (within), `>1y` (older), `2026`, `2026-12`, `2026-12-07` |

Right-clicking a column header (Name, Size, Modified, Kind) puts the usual ones in the search field.

French spellings work too (`taille:`, `modifié:`, `type:dossier`, `modifié:hier`). Filters alone list the biggest files
first with `size:`, else the latest first with `modified:`.

## Resources

Casier is built to be cheap. Nothing stays resident when the last window is closed (unless you turn on `resident`, below); the file chooser service for
browsers starts on demand and exits after two minutes without a request. Measured on the author's machine
(`scripts/measure.sh`, 6 seconds after opening, release build 1.0.x, Qt 6.11, niri):

| | Proportional memory (PSS) | Private memory | Resident (RSS) |
|---|---|---|---|
| A folder with a few files | 72 MiB | 47 MiB | 156 MiB |
| A folder with 5000 files | 85 MiB | 59 MiB | 169 MiB |

The binary is 5.4 MiB, fonts included. The window shows in about a quarter of a second. The proportional figure counts the
Qt libraries shared with other Qt applications only once; the private figure is what Casier alone costs.

These numbers are a measurement of Casier, not a promise about other programs: a Qt Quick application carries its scene
graph and its GPU driver, so Casier will not be the smallest process you can start. To compare it with the file manager
you use today, run the same script on both, with the same folder, on your own machine:

```
scripts/measure.sh casier ~/Documents
scripts/measure.sh thunar ~/Documents      # or nautilus, dolphin, pcmanfm...
```

**From version to version.** Each release is measured the same way (`scripts/measure.sh fili-file ~/Documents`, a
folder of a few dozen files with thumbnails, Qt 6.11, niri; CPU: the window left alone for 10 s after it settled), so a
release that gets heavier shows here:

| Version | CPU at rest | PSS | Private | RSS | Notes |
|---|---|---|---|---|---|
| 1.35.0 | < 1 % | 92 MiB | 79 MiB | 135 MiB | 2026-12-27 (video thumbnails and hover), folder of notes, pictures and PDFs, GPU rendering; 1.34.0 measured the same way the same day: 91 / 79 / 135 MiB, so no change (not comparable with the rows below: other folder). Folder of videos: 80 MiB PSS |
| 1.34.0 | < 0.5 % | 122 MiB | 91 MiB | 204 MiB | 2026-12-22 (kit fili-ui 0.42.1), same launch as 1.33.1; private and RSS unchanged, the higher PSS is the Qt libraries shared with fewer other processes at the time |
| 1.33.1 | < 0.5 % | 102 MiB | 92 MiB | 204 MiB | 2026-12-20 (kit fili-ui 0.42.0), started with an unknown option so the resident copy does not take the launch; 1.33.0 differs only by the icon picker focus fix |
| 1.32.0 | < 0.5 % | 78 MiB | 57 MiB | 135 MiB | 2026-12-08, split panes and pinned tabs (kit fili-ui 0.32.0), one pane; two panes at rest: 0 % |
| 1.19.0 | 0 % | | | 140 MiB | 2026-11-26, the spare window (kit fili-ui 0.7.1); the portal process 23 MiB RSS; PSS not measured |
| 1.11.0 | < 0.5 % | 100 MiB | 81 MiB | 194 MiB | |
| 1.12.0 | < 0.5 % | 100 MiB | 81 MiB | 194 MiB | Quick Look is loaded when it first opens: +22 MiB PSS, +35 MiB RSS with a PDF shown |
| 1.13.0 | < 0.5 % | 111 MiB | 77 MiB | 195 MiB | Debug panel and log: no measurable cost (PSS depends on how many Qt processes share the libraries) |

**Resident mode (optional, off by default).** With `resident = true`, `fili-file --spare` keeps a copy of Casier loaded
and hidden; opening Casier hands the launch to it, so the window appears in about 0.15 s instead of 0.4 s (measured, same
machine), and a new copy loads for the next time. It costs about 35 MB of private memory while it is on (the Qt and Mesa
libraries it uses are shared with other Qt programs). Control it with `fili-file spare on|off|status`; `fili-file spare
auto` starts it at the beginning of a session when it is on.

## Screenshots

All of them are generated by `scripts/screenshots.sh` on a throw-away home folder, so they can be regenerated for a website.

| | |
|---|---|
| ![List view, dark](docs/screenshots/01-list-dark.png) **List view** | ![Grid view with thumbnails](docs/screenshots/02-grid-dark.png) **Grid view** with thumbnails |
| ![Preview panel](docs/screenshots/03-preview.png) **Preview column** | ![Fuzzy search](docs/screenshots/04-search.png) **Search** across the folder and its subfolders |
| ![Interactive path](docs/screenshots/05-path.png) **Interactive path** with suggestions | ![Rename in place](docs/screenshots/06-rename.png) **Rename** in place |
| ![Bulk rename](docs/screenshots/07-bulk-rename.png) **Bulk rename** with a live preview | ![Compress](docs/screenshots/08-compress.png) **Compress** (zip, 7z, tar) |
| ![Light theme](docs/screenshots/09-list-light.png) **Light theme** | ![Nearby](docs/screenshots/13-nearby.png) **Nearby** sharing |

Accents, in dark and light:

| | | |
|---|---|---|
| ![Voile accent, dark](docs/screenshots/12-accent-voile-dark.png) | ![Sauge accent, dark](docs/screenshots/12-accent-sauge-dark.png) | ![Cendre accent, dark](docs/screenshots/12-accent-cendre-dark.png) |
| ![Sauge accent, light](docs/screenshots/11-accent-sauge-light.png) | ![Sable accent, light](docs/screenshots/11-accent-sable-light.png) | ![Cendre accent, light](docs/screenshots/11-accent-cendre-light.png) |

## Features

**Views and navigation**
- List, icon and column views; sort options, hidden files; live updates of the folder shown (inotify).
- Tabs: reorder, detach, pin (a pinned tab is only the icon of its folder, its name in the tooltip), close others or to the
  right, Ctrl+click or middle click opens in a new tab, files dropped on a tab.
- Change Icon… on a favorite or a pinned tab: any icon of the fili-ui kit, searched in a grid; the same icon in both places.
- Split panes (Ctrl+Shift+D / E), zoom (Ctrl+Shift+Return), move between them (Ctrl+Alt+arrows), drag grips and dividers; a
  drag between panes moves (Ctrl copies).
- Path bar with suggestions and frequent folders.
- Sidebar: favorites (reorder, choose the icon), recents, volumes, network, foldable sections, rail (Ctrl+B).

**Files**
- Copy, cut, paste, duplicate, drag and drop, undo, trash, put back, empty the trash, task queue.
- New folder, new file (Ctrl+Alt+N), rename in place, bulk rename with preview.
- Select all, invert, matching a pattern, same kind, rubber band.
- Copy the full path, the name, the name without extension or the parent folder.
- Info with SHA-256.
- Open With, Other… (with "always"), Edit and Edit With, terminal programs, Open Terminal Here.

**Finding and looking**
- Fuzzy search through subfolders with filters (see [Search filters](#search-filters)); slow mounts and folders such as
  `.git` and `node_modules` are skipped.
- Built-in **Quick Look** (Space): pictures, animations, video, audio, text, tables and archive listings (selectable,
  Ctrl+drag a block), PDF with selection and zoom, Open in Épreuve.
- Preview column, thumbnails.
- **Disk Usage** (Ctrl+Shift+U): a map coloured by kind, marking what can be regenerated; trash from it, with undo.

**Archives, volumes, network**
- Compress and extract zip, 7z and tar.* with passwords; the same without a window ([Archiveur](#archiveur-compress-and-extract-without-a-window)).
- USB drives, phones (MTP), SMB, SFTP, FTP; servers discovered on the network, Connect to Server (Ctrl+K), passwords in the
  keyring, shares of a server.

**With the other applications**
- Nearby and Share: LocalSend, Bluetooth, Facteur, Conversations.
- Print the selection (Ctrl+P) through Épreuve.
- File chooser of browsers and other programs (portal, below).
- "Add to Note" in Carnet with the selected files; files dropped on Aéroport type their paths, on Facteur attach them.

**Driving it**
- `fili-file ctl`: `state`, `actions`, `action`, `goto` (folders, `network:`, `nearby:`, `usage:`), `show`, `select`, tabs,
  view and sort.
- Optional resident mode (`fili-file spare on|off|status|auto`); `--version`, `--help`.
- Icon themes of freedesktop with variants for light icons.

## On the Filigrane desktop

- The whole menu of the window, shortcuts included, in the global menu of the fili-bar.
- **`ctl`**: `fili-file ctl …` drives the open window with named commands, listed in `shell/ctl/` (`fili-api show fili-file`) and
  checked against the code by the CI. Scripts and the assistant call a command by its name instead of reading screenshots or
  simulating keystrokes: faster, more reliable, and far fewer tokens.
- **Lia** (optional): the button of the header, "Ask Lia…" in the menu or Mod+Ctrl+Y opens a session scoped to this
  application, which already knows its commands.
- Named themes, light, dark and accent followed live; header and status bar can be hidden; window buttons, window actions
  panel and Minimize.
- Debug panel (Ctrl+Shift+L) and log; a real bug becomes an incident (nothing is reported without your agreement).
- About card, French translation, optional settings in `~/.config/filigrane/fili-file.toml`.

## Archiveur: compress and extract without a window

The compress and extract engine of Casier also runs as **Archiveur**, with no window and no Qt start-up (about 10 ms):
`fili-archive` and `archiveur` are other names of the `fili-file` binary, like `casier`, and `fili-file archive ...` does the same.
It is what a double click on an archive from the browser or a notification runs, and what scripts and assistants call.

```
archiveur pack photos/              # photos.zip, next to the folder
fili-archive unpack backup.tar.zst  # a folder next to the archive
fili-archive list backup.tar.zst
fili-archive about                  # version, commands, formats
```

`pack [-f zip|7z|tar.gz|tar.xz|tar.zst] [-l fast|normal|best] [--no-hidden] [--password-stdin] [-q] [-o OUT] FILE...`,
`unpack [--password-stdin] [-o FOLDER] ARCHIVE...`, `open` (same as `unpack`, for the file association), `list`, `about`
(see `man fili-archive`). It never overwrites (`Archive 2.zip`), the result only appears once finished, an archive is
extracted into a folder of its own, a password never goes through the arguments, and the paths created are printed, one per
line. Outside a terminal the result is announced with `notify-send` (English or French). With Filigrane's `fili-tx`, each
call is a transaction that `fili-tx undo` reverses; `-q` skips that and the notification (Casier has its own panel and undo).
Default format: `zip`, or `$FILI_ARCHIVE_FORMAT`. The icon uses the "archive" glyph of [Lucide](https://lucide.dev) (ISC).

## Install

```
make                  # build
sudo make install     # installs under /usr/local; PREFIX=/usr for a system package, DESTDIR for packagers
```

The build needs a Rust toolchain (edition 2024, Rust 1.85 or newer), a C++17 compiler, `pkg-config` and the Qt 6
development files (base, declarative, svg). `make` finds `qmake` by itself; set `QMAKE=/path/to/qmake6` if yours is
elsewhere. A linker such as `mold` or `lld` makes linking much faster.

| | Build | Run |
|---|---|---|
| Void | `qt6-base-devel qt6-declarative-devel qt6-svg-devel qt6-multimedia-devel qt6-pdf-devel` | `qt6-declarative qt6-svg qt6-multimedia qt6-pdf qt6-wayland wl-clipboard glib shared-mime-info adwaita-icon-theme util-linux` |
| Arch | `qt6-base qt6-declarative qt6-svg` | `qt6-wayland wl-clipboard glib2 shared-mime-info adwaita-icon-theme util-linux` |
| Debian / Ubuntu | `qt6-base-dev qt6-declarative-dev libqt6svg6-dev` | `qt6-wayland wl-clipboard libglib2.0-bin shared-mime-info adwaita-icon-theme` |
| Fedora | `qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtsvg-devel` | `qt6-qtwayland wl-clipboard glib2 shared-mime-info adwaita-icon-theme` |

Only the Void names were checked against a package repository; the others are the usual ones and may differ slightly.

Optional programs: `poppler` / `poppler-utils` (`pdftoppm`, PDF thumbnails), `udisks2` (mount and eject), `gvfs`
(network places, phones), `tar`, `zip` and `7z` (compress and extract), `fili-share` (Nearby and Share), `quicklook` (the Space preview window). A feature whose
program is missing is switched off; nothing else depends on them.

The fonts (Jost, JetBrains Mono, Fili Icons) are inside the binary: no font to install.

## Configuration

`~/.config/filigrane/fili-file.toml`, optional. [`fili-file.toml`](fili-file.toml) in this repository lists every
editable setting (general settings and the whole theme) with its default value, all commented out. To use it:

```
mkdir -p ~/.config/filigrane
cp fili-file.toml ~/.config/filigrane/fili-file.toml    # after `make install`: /usr/local/share/doc/fili-file/fili-file.toml
```

Then uncomment only the lines you want to change; a key you leave out keeps its default. Flat settings:

```toml
view = "list"             # "list", "grid" or "columns"
show_hidden = false
sort = "date"             # name, size, date (modified), kind, created, permissions, owner
sort_desc = true          # most recently modified first
window_buttons = true     # Close and Window buttons at the right of the toolbar
resident = false          # keep a hidden copy loaded so that Casier opens at once (see Resources)
columns = "size,modified"
start = "~/Documents"     # folder opened when started without an argument
icon_theme = "Papirus"    # default: the desktop's icon theme
folder_icon = "folder"    # icon name for every folder (default: the theme's, else "folder")
file_icon = ""            # icon name for every regular file (default: by type)
```

Colors, fonts, sizes and radii live in the `[theme]`, `[theme.dark]`, `[theme.light]` and `[theme.accents]` sections.
`~/.config/filigrane/theme.toml` (same sections) applies to every Filigrane application, and a named theme
(`fili-theme use`, `[theme] base`) sits below it. The first one found wins, in this order: `fili-file.toml`, `theme.toml`,
the theme in use, the reference theme of the [fili-ui](https://github.com/filigrane-os/fili-ui) kit.

**Icon themes.** Casier follows the freedesktop icon theme specification (`index.theme`, `Inherits`, hicolor last) and
uses the theme set in `icon_theme`, else the desktop's (gsettings, then GTK `settings.ini`), else Adwaita. A theme can
add three optional hints to its `index.theme`, ignored by other applications: `X-Fili-FolderIcon`, `X-Fili-FileIcon`
and `X-Fili-GlyphDir`.

**Light and dark.** Followed from the desktop (settings portal, `org.freedesktop.appearance`), live. Filigrane's own
state file takes precedence when it exists.

**Languages.** English, plus a French catalog built into the binary. To add one without recompiling, put
`<language>.json` (same format as [`i18n/fr.json`](i18n/fr.json)) in `$XDG_DATA_DIRS/fili-file/i18n/`.

## File chooser portal

`make install` also installs the backend description for `xdg-desktop-portal`. It is only used on the desktops listed in
`filigrane.portal` (`UseIn=`, niri by default); to use it elsewhere, add it to your `portals.conf`:

```
[preferred]
org.freedesktop.impl.portal.FileChooser=filigrane
```

## Development

```
make test                      # unit tests
make check                     # unit tests, translation catalog, headless scenarios
```

`tests/run.sh` drives a headless instance (`QT_QPA_PLATFORM=offscreen`) through `fili-file ctl`, in a throwaway
`HOME`, and checks the result on the file system.

## License

GPL-3.0-or-later, see [`LICENSE`](LICENSE). The embedded fonts keep their own licenses (SIL OFL for Jost and JetBrains
Mono, ISC for the Lucide icons behind Fili Icons) in [`licenses/`](licenses/). The application icon is derived from
Nordic-Slot-Dark-Icons (GPL-3.0).
