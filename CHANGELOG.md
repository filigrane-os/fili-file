# Changelog

## 1.36.1

- Menus: one taller than the window scrolls, a submenu without room beside its menu takes its place with a row to go back,
  and the arrow keys skip separators and unavailable entries in submenus too (fili-ui kit v0.46.0).

## 1.36.0

- Themes may bring ornaments ([decor] of the theme file, see the noel theme): snow, a frame and figures around the window, in the sidebar, on dialogs and buttons. A window that is already open takes them, and gives them back, when the theme changes. Nothing changes under a theme without them (fili-ui kit v0.43.1).
- Menus open at the pointer when the theme insets the content of the window.

## 1.35.0

- Videos have a thumbnail, and in the icon view moving the pointer across one shows pictures taken over its whole
  length (both need `ffmpeg`).
- `type:` also takes a list (`type:gif,jpg`), plurals (`type:videos`) and a space after the colon.
- A PDF thumbnail no longer lets the icon of the type show around it.

## 1.34.0

- Its pane in Réglages: `shell/settings/casier.toml`, installed in `/usr/share/filigrane/shell/settings/`, replaces the
  Casier section of the shell's own settings page.
- Views for Disposition: the ctl catalog declares the views the window can open on (`fili-arrange 'Name:view'`).
- Save picker: the proposed name is focused and selected when the picker opens, and kept when a folder loads or refreshes.
- Resident mode: a claimed spare window no longer writes its environment while Qt runs (a race in glibc); the launch's
  variables are kept aside and read from there.
- Rust rules: clippy pedantic in `make check`, unsafe code only in `src/sys.rs` and the Qt bridge, owned file
  descriptors (the udev watcher no longer leaks one), checked integer conversions.
- fili-ui 0.42.1.

## 1.33.1

- Closing the icon picker gives the focus back to the file list (it logged a QML error and left the focus nowhere).

## 1.33.0

- Pinned tabs are compact: only the icon of their folder, the name in the tooltip, so the text can no longer overflow.
- Change Icon… on a favorite or a pinned tab opens the kit's icon picker (every icon of the kit, a search field, a grid);
  the choice is kept per folder and shows in the tab and in the sidebar. ctl: `tab pin|unpin`, `tab icon`.
- Save picker: navigating between folders keeps the proposed name; only a file chosen by the user fills it.
- fili-ui 0.42.0.

## 1.32.2

- The tools of a pane are faded over the files, and opaque while the pointer is on them (fili-ui 0.41.0).

## 1.32.1

- When the system refuses a folder watcher (too many inotify instances or watches), the reason is written in the journal
  (Debug Logs) instead of the folder silently ceasing to follow its changes. Needs fili-ui 0.35.0.

## 1.32.0

- Split panes: a tab shows several folders side by side. Split Right (Ctrl+Shift+D), Split Down (Ctrl+Shift+E), Close
  Pane, Zoom Pane (Ctrl+Shift+Return) and moving between panes (Ctrl+Alt+arrows) are in the View menu; each pane has its
  own folder, view and preview. Drag a pane by its grip onto another pane, a tab or out of the window; drag the dividers
  to resize. Files dragged from one pane to another are moved (Ctrl copies) and can be undone.
- A folder opens in a new tab with Ctrl+click or a middle click in the sidebar, and with Ctrl+double-click or a middle
  click in the list (Ctrl+click still adds to the selection).
- Right-click a tab: Pin Tab, Close Tab, Close Other Tabs, Close Tabs to the Right. A pinned tab stays first, has no
  close button, is spared by the two last ones and comes back in the next window opened without a folder.
- In a narrow pane, the list drops its optional columns so the names stay readable; the path at the bottom keeps its
  last folder in view.
- fili-ui kit 0.32.0.

## 1.31.0

- Search filters: `type:` (image, video, audio, text, doc, archive, folder or an extension), `size:` and `modified:`,
  alone or with words (`report type:pdf size:>1M`). French spellings work too.
- Right-click a column header (Name, Size, Modified, Kind) to add the usual filters to the search; the field says that
  filters exist.
- Column view: search results are listed full width instead of between unrelated columns.
- Search answers faster in large folders: only the results shown are sorted.

## 1.30.2

- Column view: the horizontal scroll bar comes from the kit (fili-ui 0.26.0, `FiliHScrollBar`).

## 1.30.1

- Column view: the parent columns and the column of the selected folder follow their folders when they change on disk.
- Share: the share sheet of the kit (0.25.0), which offers the applications that receive files (Facteur, Conversations)
  next to Bluetooth and LocalSend.

## 1.30.0

- Column view (View > View as Columns, Ctrl+3), as in the Finder: the parent folders, the folder shown and the content of the selected folder (or the preview of the selected file) side by side, with a horizontal scroll bar (fili-ui 0.24.1).

## 1.29.0

- Print: the selection is one job in the Print panel

## 1.28.0

- A Minimize button in the header (fili-ui 0.24.0): the window is put aside in the taskbar and comes back to its place (`fili-window`).

## 1.27.0

- Print: File > Print… (Ctrl+P) sends the selected files to the Print panel

## 1.26.0

- Favorites: a favorite takes the icon of your choice (right click > Change Icon).
- Open With > Other…: the search ignores case and accents.
- Another theme's accent (Luxe's gold) colours the folders; the file icons stay neutral so a folder is told from a file.

## 1.25.2

- Theme: fili-ui 0.20.0 (the theme's colours by name, secondary and info roles).

## 1.25.1

- Search: the results can be used while the search is still going. The list no longer starts again from the top at every
  batch of the index: once pointed at, scrolled or selected, the rows stay where they are and what is found next goes to the
  end. A file changing in the folder no longer empties the results.

## 1.25.0

- New File (Ctrl+Alt+N), in the context menu and the menu bar: an empty file in the folder shown, renamed in place at once, so
  that the name typed, extension included, says what it is. `fili-file ctl action new-file [NAME]`.
- Rename: a click elsewhere that validates a name no longer raises "ReferenceError: view is not defined" when the row is gone
  by the time the click is redone.

## 1.24.0

- Named themes (`fili-theme use`, Settings > Appearance) now apply to Casier: the theme is read by the shared reader of the fili-ui kit.

## 1.23.0

- The sidebar folds to a rail of icons with their names under them: the button at the start of the header, Ctrl+B,
  View > Fold Sidebar to Icons, and by itself below 900 px of window width. The choice is kept between launches.
- The keyboard cursor follows a favorite that was dragged to another place.
- fili-ui kit v0.18.0.


## 1.22.0

- Quick Look of a text, a table or a folder listing: hold Ctrl and drag to select only the text inside a rectangle (a column
  of a CSV, of `ls -l`); Copy takes the block. fili-ui kit v0.12.0.

## 1.21.2

- Open With: an application that asks for a terminal (Neovim, htop…) runs in the user's terminal ($TERMINAL, xdg-terminal-exec,
  then Aéroport, foot, kitty…, each with its own syntax) instead of always foot.

## 1.21.1

- Sidebar: the glyphs take the accent colour again (the bright accent on the place shown), as before 1.20.0; the headings and
  the neutral selection wash stay.
- File list and grid: the file icons take the accent colour of the mode, like the folders: the theme's blank document keeps its
  shading in the accent, the file type glyphs were grey.

## 1.21.0

- Disk Usage, in Locations of the sidebar (the home folder) and in View > Disk Usage… (Ctrl+Shift+U, the folder shown): what
  fills it, as a map of tiles sized by the space each item really takes on the disk, in place of the file list. The scan stays
  on the folder's file system, follows no link and counts a hard-linked file once. Tiles are coloured by kind (videos, pictures,
  sound, documents, archives, code); folders a program makes again by itself (caches, node_modules, Rust target, Python virtual
  environments…) carry ↻ "can be regenerated", and the footer says how much of the folder they hold. Click a folder to go into
  it, the path at the top or Backspace to come back, Esc or another place to leave; right click (or Ctrl+click) marks items,
  Move to Trash sends them through Casier's trash (Undo brings them back); Show in Casier goes to the item.
  `fili-file ctl goto usage:`, `action disk-usage`, `state` gives `disk_usage`.

## 1.20.0

The "night ink" look of `fili-ui` v0.9.1, as in Facteur.

- Header: the back / forward arrows are the kit's two frameless buttons; the search field is the kit's (a magnifier, no frame
  until it has the focus, tinted while a search filters the folder, a × that clears it); the view switch shows only the current
  mode with a ▾ when the window is narrow.
- Sidebar: section headings in tracked small capitals aligned on the glyphs, the fold arrow on the right (shown while folded or
  under the pointer); glyphs in the secondary text colour; the place shown on the neutral selection wash, not the accent.
- File list and grid: a selected item is on the neutral selection wash with its text in the usual colour (no accent); hover and
  the lines between header, sidebar, list and footer are lighter.
- Quick Look: Open in Épreuve in its header, for the files Épreuve reads.
- The FileChooser portal service runs as `fili-file-portal` in ps, top and pkill, so it is never mistaken for a window of Casier.

## 1.19.0

- The Window button of the header is the kit's (`fili-ui` v0.7.1): a click maximizes the column (niri's Mod+F) or gives it back its
  width, and its picture shows which; resting the pointer on it for a second opens the window panel, a right click opens it at once.
- A clearer selection from the kit: the current tab, the selected sidebar row and selected text are a translucent wash of the accent
  instead of grey steps; the kit's dialogs have a × at the top right.
- `make run` starts a fast development build with the QML read from the source folders: a change of a .qml file needs no build.

## 1.18.0

- The tabs are the same in every Filigrane application now, and a tab can always be moved, closed and detached: drag it sideways (the others make room; Ctrl+Shift+Left / Right on the keyboard), close it with the × that shows on hover and on the current tab, a middle click or Delete, detach it by dragging it far from the bar (it turns half transparent, then becomes a window). Files dropped on a tab still go into its folder. The row is the `fili-ui` one (v0.3.0) instead of a copy.
- The context menu, the view switch (list / icons), the window actions panel, the log panel and the "Ask Lia" button also come from `fili-ui` (v0.3.0): same look and behaviour as in the other applications. The context menu is now as wide as its longest entry instead of a fixed 220 pixels.
- `make check` reads the texts of the shared components when it checks the translation catalog.

## 1.17.0

- The favorites of the sidebar can be reordered inside their section: drag one with the mouse (it follows the pointer, the row it would take is highlighted and a line shows where it lands), or use Alt+Shift+Up / Alt+Shift+Down on the row the keyboard is on (also in the Go menu and as `ctl` actions `move-favorite-up` / `move-favorite-down`). The order is kept as usage state; the GTK bookmarks file, shared with other programs, is not touched. Recents and Locations keep their automatic order.
- The sidebar glyphs show again under software rendering (the Filigrane session): they are tinted in the file instead of by a shader effect, which draws nothing there.
- The shared controls and theme tokens (focus ring, buttons, scroll bar, kinetic scrolling, window glyph) now come from the `fili-ui` crate (v0.1.0) instead of local copies, so every Filigrane application gets the same fix at once.
- Usage state moves into its own folder, `~/.local/state/filigrane/fili-file/` (`ui`, `view`, `columns`, `visits`, `servers`, `favorites`), instead of `fili-file-<name>` files next to those of the other applications. Existing files are moved the first time they are read.

## 1.16.0

- The assistant is now named Lia: the header button and the menu entry say "Ask Lia", and the hidden brief is `shell/lia/<app_id>.md` (the older `rob/` is still read).
- A catalog of the commands of the window (`shell/ctl/<app_id>.json`, `fili-api show`) that follows the shared format; the assistant is driven by `fili-ai` as one client of the Filigrane contracts.

## 1.15.0

- Everything Casier brings to the desktop now lives in this repository and is installed with it (`make install`): besides the launchers, icons and portal, what the Filigrane shell reads, in `shell/`, instead of being kept in the distribution's repository: the fallback menu of the bar (`shell/appmenu/fili-file.json`) and the brief of Rob for this application (`shell/rob/fili-file.md`). The package puts it in `/usr/share/filigrane/shell/`, `fili-bar link-system` (run at login) links it into the menus; a menu or brief of your own with the same name wins.
- New `make install-data` (everything but the program and its aliases). `scripts/check-shell-menu.py` (run by `make check`, so by the CI) checks that the bar menu has the same commands, labels and shortcuts as the application's menu (`menuActions` of `qml/Main.qml`), and that the brief of Rob exists.

## 1.14.0

- Header: an Ask Rob button (speech bubble, left of the window button) shows Rob's small floating field for Casier (`fili-chat here`); it only shows where `fili-chat` is installed.
- Quick Look follows the default audio output of the system instead of the one found when the window opened.
- Context menu: the submenu state is reset before the items are swapped (fixes a TypeError when the menu is reopened, #1).

## 1.13.0

- Debug panel: View > Debug Logs (Ctrl+Shift+L) shows the log of the window in a band above the status bar, with selectable text, a filter (All / Warnings / Errors), Copy, Clear, Open file and Ask Rob. The log is also kept in `~/.local/state/filigrane/logs/fili-file.log` (rotated at 1 MB).
- Incidents: a crash or a QML error is recorded in `~/.local/state/filigrane/incidents/` with the last log lines and reported by `fili-incident` (a notification, then Rob, who can file or +1 the issue in `filigrane-os/fili-file` with the user's agreement). Off with `[debug] incidents = "off"` in `fili-file.toml`.

## 1.12.0

- Quick Look in the window: Space opens an overlay on the current row instead of the external `quicklook` script. Pictures (animated ones too), videos and sounds play in it (Space plays or pauses), text, tables and folder listings show as selectable text, and PDF pages are drawn by QtPdf. Left / Right (and the other arrow keys) move through the folder and the overlay follows; Esc closes it, and so does a change of folder.
- PDF in Quick Look: a drag selects text with the mouse or the touchpad, even when it starts in the margin or ends past the end of a line; Ctrl+C and Edit > Copy copy the selected text, Ctrl+A selects the page. A pinch on the touchpad, Ctrl + wheel and Ctrl+Plus / Minus / 0 zoom.
- While Quick Look is open, Copy and Select All (shortcut and menu bar) act on the text it shows rather than on the files.
- Quick Look is loaded the first time it opens: a window that never shows it does not load QtMultimedia, FFmpeg or QtPdf (about 25 MiB).
- New runtime dependencies: `qt6-multimedia` and `qt6-pdf`.

## 1.11.0

- Recursive search (Ctrl+F) no longer crawls slow mounts: network file systems and FUSE drives (cloud drives such as rclone, sshfs, gvfs, NFS, SMB) below the searched folder are listed but not entered, so a search from the home folder does not hang on them. Searching from inside such a mount still walks it, with two readers.
- The search walks the folder tree with several threads (one per core, 2 to 6) instead of one, and no longer descends into `.git`, `node_modules`, `__pycache__`, `.cache`, `.venv`, `.npm`, `.rustup` or a Cargo `target` folder (the folder itself is still listed).

## 1.10.0

- Headless window: the header (navigation, title, search, window buttons) and the status bar can be hidden with `[window] header = false` / `footer = false` in `~/.config/filigrane/theme.toml` or `fili-file.toml`, with `--no-header` / `--no-footer` (and `--header` / `--footer`) at launch, or from Settings > Appearance of the shell. Open windows follow the file live. Ctrl+F shows the search while it is used; the status bar comes back for an operation, an error, a notice, a typed path, a task list, search results or picker mode. New menu entries Show Header and Show Status Bar change one window only.

## 1.9.0

- Open With lists the applications of the file type, then **Other…**: a dialog with every installed application and a search field. Its checkbox ("Always open files of this type with this application") makes the chosen application the default of the type (`~/.config/mimeapps.list`), so double click uses it too.
- New **Edit** and **Edit With** entries: Edit opens the preferred editor of the type, Edit With lists the editors (applications made for editing, every text editor for a text type) and has the same **Other…** dialog. The editor chosen with "Always edit…" is kept in `~/.local/state/filigrane/fili-file/editors.list`.

## 1.8.0

- Common window anatomy shared with the other Filigrane applications (Facteur first): the footer is on the recessed background, the tabs take Facteur's look (a 40 px band with a line below, 28 px tabs, the current one on a lighter fill; the `×`, middle click, drag and drop of files and drag to reorder stay), and every scrollable view (sidebar, preview, Nearby, batch rename list, Window Actions panel) has the same inertial scrolling and thin scroll bar.
- Sidebar: the section headings (Favorites, Devices, ...) fold and unfold with a click, with the ▾ / ▸ arrow; Up and Down skip the rows of a folded section.
- New theme keys `tab_bar_height` and `tab_height` (see `fili-file.toml`).

## 1.7.0

- SMB: connecting to a server by its address (`smb://host/`, without a share) works again: the server root is mounted before its shares are listed (gvfs does not mount it by itself, `gio list` failed with "The specified location is not mounted").
- Sidebar: the shares mounted from a server appear under its row, indented, one per line; each has its own eject button.
- The cross of a server in the sidebar disconnects it: its shares are unmounted before it is forgotten (the row came back as long as a share stayed mounted).
- Password fields (Connect to Server, archive password): a "Show" / "Hide" button next to the field reveals what is typed.
- Resident mode fixes: a launch that arrives while the spare is still loading no longer opens two windows; the next spare is started by a detached process (it no longer depends on the window staying open for 3 s); an update that replaces the binary retires the old spare at the next launch; the first folder of a claimed spare counts as a visit and no longer leaves a bogus Back entry; the focus token and search path of the launch reach the window; `--spare` is only a subcommand as the first argument; the socket folder is private from its creation.

## 1.6.0

- **Resident mode** (optional, off by default): `resident = true` in `fili-file.toml`, or `fili-file spare on`, keeps a hidden copy of Casier loaded; opening Casier shows its window in about 0.15 s instead of 0.4 s. About 35 MB of private memory while on; a new copy loads after each opening. `fili-file spare on|off|status|auto`.
- Paste and copy into network places (gvfs: FTP, SMB, SFTP...) work: the copy no longer fails, and is no longer removed, when the share refuses `chmod`.
- `fili-file.toml` in the source tree lists every editable setting, commented out, to copy to `~/.config/filigrane/`; the README explains how.

## 1.5.2

- Search: while the index of a large folder is still being built, the list says "Searching…" instead of "Empty folder".

## 1.5.1

- `fili-file --version` (`-V`) and `--help` (`-h`) print and exit; before, the flag opened a window.

## 1.5.0

- **Archiveur**: the compress and extract engine runs without a window as `fili-archive` and `archiveur`, other names of
  the `fili-file` binary (like `casier`), and `fili-file archive ...` still works. It was a separate tool of the
  Filigrane repository next to a copy of the same code in Casier; there is now one engine.
- New commands: `list ARCHIVE`, `open ARCHIVE...` (file association), `about` (the About card: version, commands,
  formats) and `--version`.
- Outside a terminal the result is announced with `notify-send`, in English or French. With Filigrane's `fili-tx` every
  call is a transaction (`fili-tx undo`); `-q` skips both. Casier keeps using `-q`.
- Installed: `fili-archive.desktop` (a hidden file handler for the archive types), its icon, the `fili-archive(1)` manual page
  and the aliases; the package needs `libnotify`.
- `tests/archive.sh`: 31 end-to-end checks (every write format, passwords, refusals, About), run by `make check`.

## 1.4.3

- Default sort: most recently modified first (`sort = "date"`, `sort_desc = true`, both editable in `fili-file.toml`;
  a sort chosen in the window still wins).
- Window panel, Arrange: "Join left/right" is niri's consume-or-expel, which takes the window out of its column when
  it shares it. The tile now says and shows what it will do ("Leave column left/right" in a shared column). Tabs and
  Move up/down are dimmed when the column holds only this window.
- Changing the sort (header click, View menu, `ctl sort`), ascending or descending, scrolls the list back to its top;
  the selection stays.
- A list or grid that gets taller (a window leaving a column, a resize) goes back to the top when everything fits,
  instead of staying scrolled.

- Window panel: the tiles that describe the window as it is now are highlighted (fullscreen, floating, full width,
  maximized to the edges). niri does not report the other states (centered, tabbed, preset sizes).
- Window panel: the layout adapts to the room the window leaves: more columns in a short window, a scrolling card
  when even that is too tall, so it is always shown completely.
- Double click and Open With launch the default application directly and raise its window if it was already open.

- Mouse wheel: the inertia handler of the lists took the wheel events of a mouse and ignored them, so nothing
  scrolled. It now scrolls by steps for a wheel and keeps the momentum for a touchpad.
- Open With: when the chosen application is already running (it opens the file in its existing window, which Wayland
  does not let it focus), Casier brings that window to the front under niri.

## 1.4.2

- Window panel: keyboard navigation. The first tile is selected when it opens; arrows move (left/right through the
  tiles, up/down by rows), Home/End, Tab, Enter or Space runs the tile, Esc closes. A pointer resting under the panel
  does not take the selection.

## 1.4.1

- Window buttons: the right margin of the Close button equals the margin above it, and the Window button is a plain
  square. "Show Window Buttons" and "Window Actions…" moved from the View menu to a new Window menu of the bar.

## 1.4.0

- Two buttons at the far right of the toolbar: Close (a cross), and Window, which opens a panel of window actions, one
  clickable tile with its own pictogram each. Under niri: fullscreen, maximize, fill the width, preset widths and
  heights, center, floating, move or join columns, tabbed column, overview, send to another workspace or monitor,
  screenshot. On any other desktop: fullscreen, maximize, minimize.
- Hide them with `window_buttons = false` in `fili-file.toml`, or with View > Show Window Buttons (the menu choice
  wins). View > Window Actions… (Ctrl+Shift+W) opens the panel from the keyboard.

## 1.3.2

- A network share opened from its mount folder is named "share on Server" (for example "sauvegarde on Nas") in the window
  title, the path bar and the Recents list, instead of the technical `smb-share:server=…,share=…,user=…`. The path bar
  starts at the share and no longer shows the `gvfs` folders.

## 1.3.1

- Default accent: sand in dark mode, slate in light mode (it was mist / black). Folder icons follow. A chosen accent is unchanged.
- Type scale +1 px (14 / 13 / 12 / 11): Jost has a small x-height, so the sizes copied from Apple's Lucida Grande looked small.

## 1.3.0

- Servers in the sidebar: one row per server (`Nas`), no longer one per share. A click lists the server's shares as
  folders; opening one connects it and opens it. The cross forgets the server and its password.
- Remember password: a check box in Connect to Server keeps the password in the user's keyring (Secret Service, through
  `secret-tool`: gnome-keyring, KeePassXC...), never in a file of ours. A kept password is used by every later connection
  to that server, so a click asks for nothing.
- Favorites and recent folders inside a network share stay in the sidebar when the share is not mounted; a click
  reconnects the share (with the kept password) and opens the folder. When there is no kept password or it was refused,
  Connect to Server opens with the address filled in.
- A network address typed in the path bar opens the server (`smb://host/`) or connects the share (`smb://host/share`).
- Shares and other network entries without a date show a dash instead of 1970.

## 1.2.3

- Fixed: Connect to Server (Ctrl+K, and a server clicked in the sidebar) did nothing: the button showed "Connecting…"
  forever because `connectServer` was never exposed to the interface. It has not worked since it was added. A new test
  makes the build fail when the QML calls a function that is not exposed.

## 1.2.2

- Connecting to a server writes a journal, `~/.cache/fili-file/connect.log`: the questions gio asked, which kind of answer
  was sent (never a password) and how it ended. Read it when a server will not connect.

## 1.2.1

- Connecting to an SMB server given without a share (`smb://host/`, what a discovered server fills in) now works: an SMB
  server has no folder of its own, so Casier lists its shares with the credentials you typed and connects each of them (up
  to 8). The first one opens, the others appear in the sidebar.
- A refused password fails at once with "Wrong user name or password" instead of waiting 60 seconds.

## 1.2.0

- Servers on the local network are discovered: those that announce `_smb._tcp` or `_sftp-ssh._tcp` (multicast DNS: NAS
  boxes, Macs, Linux machines running Samba or SSH) appear in the sidebar under Locations. A click opens Connect to Server
  with the address already filled in, so only the user name and the password are left to type. The scan runs when the
  window opens and every two minutes, without any extra daemon (avahi is not needed). Windows PCs usually do not announce
  themselves this way: Connect to Server still reaches them.

## 1.1.0

- Compress and extract no longer need the Filigrane `fili-archive` tool: Casier has its own archive code
  (`fili-file archive pack|unpack`) that drives `tar`, `zip` and `7z`. `fili-archive` is still used when it is installed.
- Light mode: a theme can ship `<name>-light.svg` next to an icon, used instead of it on a light background. The pale file
  icon of the Filigrane theme was nearly invisible on a light background.

## 1.0.1

- Fixed: dragging an item onto a folder inside Casier copied it instead of moving it. Ctrl now asks for a copy; a drag from
  another application keeps the action it proposes.

## 1.0.0

First stable release.

- Works on any distribution: any freedesktop icon theme, fonts embedded in the binary, own translation catalog, optional
  programs detected at run time (terminal, `fili-archive`, `fili-share`), light and dark mode from the desktop.
- `casier` command alongside `fili-file`.
- `make install`, GPL-3.0-or-later license.

### Not re-verified by hand before this release

The automated checks pass (unit tests and the headless scenarios of `tests/`). These manual checks of the acceptance
list (`ACCEPTANCE.md`) were not repeated for 1.0.0, because they need a pointer, other applications or real devices:
Delete and Ctrl+Z, double-click on folders, files and archives, rubber-band selection, context menus, wheel and
touchpad scrolling, in-place rename and rename conflicts, drag and drop (several items, sidebar places, tabs, from and
to other applications, Esc to cancel, name conflicts), the menu entries of the fili-bar, path entry and suggestions,
hidden files, connecting to a server (Ctrl+K), closing the window during a copy.
