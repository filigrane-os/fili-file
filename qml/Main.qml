// Window of fili-file: toolbar (back, forward, path), sidebar, list, status bar.
// Shortcuts: Alt+Left / Alt+Right history, Alt+Up parent, Ctrl+L path (fzf-like suggestions: Up/Down, Tab, Enter), Ctrl+F or / recursive fuzzy search, Ctrl+H hidden files, Ctrl+Shift+P preview panel, F5 reload,
// Ctrl+C / Ctrl+X / Ctrl+V copy, cut, paste, F2 rename, Ctrl+Shift+N new folder, Ctrl+Alt+N new file, Delete trash,
// Ctrl+Z undo, Ctrl+A select all, Esc cancels the copy in progress,
// Ctrl+1 / Ctrl+2 list / grid view, Ctrl+Shift+Delete empties the trash, Ctrl+W or Ctrl+Q close; back/forward mouse buttons.
// Picker mode (fili-file --pick, started by the FileChooser portal): confirmation bar at the bottom (name when
// saving, filters, Cancel, Open/Save); file operations are disabled.
import QtQuick
import QtQuick.Controls.Basic
import Fili.Files
import Fili.UI

ApplicationWindow {
    id: win
    // The kit reads the theme through the application's object. Evaluated first: a ListView does not move again when its
    // leftMargin changes after creation, so the tokens must be right from the first binding
    readonly property bool kitReady: { FiliHost.backend = Fili; return true; }
    // Fonts embedded in the binary (fonts/, licenses/): same look on every distribution
    FontLoader { id: fontText; source: "qrc:/qt/qml/Fili/Files/fonts/Jost-Variable.ttf" }
    FontLoader { id: fontMono; source: "qrc:/qt/qml/Fili/Files/fonts/JetBrainsMono-Variable.ttf" }
    FontLoader { id: fontIcons; source: "qrc:/qt/qml/Fili/Files/fonts/FiliIcons.ttf" }
    width: 900
    height: 560
    minimumWidth: 520
    minimumHeight: 300
    // Resident mode: a loaded spare keeps its window hidden until a launch claims it (see spare.rs)
    property bool warm: Fili.isSpare()
    visible: !warm
    color: FiliTheme.background
    title: picking ? Fili.pickTitle() : win.searchLabel !== "" ? win.searchLabel : win.folder.shown === "/" ? "/" : (win.names >= 0 ? Fili.nameOf(win.folder.shown) : "")

    // Bumped when the places change: the readable name of a network share depends on the servers found on the network
    property int names: 0
    Connections {
        target: Fili
        function onPlacesChanged() {
            win.names++;
        }
    }

    // Name of the search in progress (typed or results from the assistant), empty outside a search
    readonly property string searchLabel: win.folder.filter.trim() !== "" ? Fili.tr("Search “%1”").replace("%1", win.folder.filter.trim()) : win.folder.results !== "" && win.folder.results !== "…" ? win.folder.results : win.folder.results !== "" ? Fili.tr("Search results") : ""

    // File picker mode
    readonly property string pickKind: Fili.pickKind()
    readonly property bool picking: pickKind !== ""
    // Optional programs: the features that need them are switched off when they are not installed
    readonly property bool hasArchive: Fili.hasTool("fili-archive")
    readonly property bool hasShare: Fili.hasTool("fili-share")
    // Entry 0: all files (default); entry i: filter i - 1 of the application
    readonly property var pickFilters: picking ? [Fili.tr("All files")].concat(JSON.parse(Fili.pickFilters())) : []
    property int pickFilterIndex: 0
    // Paths the button would validate (empty: button greyed out)
    function pickedPaths() {
        if (!picking)
            return [];
        if (pickKind === "save") {
            const n = nameInput.text.trim();
            return n !== "" && n.indexOf("/") < 0 ? [win.folder.path + "/" + n] : [];
        }
        const sel = Object.keys(win.files.selected);
        if (Fili.pickDirectory()) {
            const dirs = sel.filter(p => win.folder.pathIsDir(p));
            if (dirs.length !== sel.length || (!Fili.pickMultiple() && dirs.length > 1))
                return [];
            return dirs.length > 0 ? dirs : [win.folder.path];
        }
        if (sel.length === 0 || sel.some(p => win.folder.pathIsDir(p)) || (!Fili.pickMultiple() && sel.length > 1))
            return [];
        return sel;
    }
    readonly property var picked: pickedPaths()
    function pickAccept() {
        if (picked.length === 0)
            return;
        if (pickKind === "save" && Fili.pathExists(picked[0])) {
            const name = picked[0].split("/").pop();
            win.ask(Fili.tr("Replace “%1”?").replace("%1", name), Fili.tr("A file with this name already exists. Replacing it overwrites its content."), Fili.tr("Replace"), () => Fili.pickFinish(picked.join("\n"), pickFilterIndex - 1));
            return;
        }
        Fili.pickFinish(picked.join("\n"), pickFilterIndex - 1);
    }
    // Double click or Enter on a row: a folder opens; a file is chosen in picker mode
    function openRow(row) {
        if (picking && !win.folder.pathIsDir(win.folder.pathAt(row))) {
            if (pickKind === "save")
                nameInput.text = win.folder.pathAt(row).split("/").pop();
            else
                win.files.select(row);
            pickAccept();
            return;
        }
        show(win.folder.activate(row));
    }
    Connections {
        target: win.files
        // Save picker: only a file the user chose fills the name (like macOS); a selection made by the program (landing
        // in a folder, coming back from a subfolder) keeps the name proposed by the application or typed by the user
        function onChosen(path) {
            if (win.pickKind === "save" && !win.folder.pathIsDir(path))
                nameInput.text = path.split("/").pop();
        }
    }

    // The folder of the window is the one of the active pane of the tab shown (each pane has its own FolderModel and
    // FileList: see paneComponent). Until the first tab exists, an empty model and a hidden list stand in for them
    FolderModel { id: idleFolder }
    readonly property var tab: tabIndex >= 0 && tabIndex < tabs.length ? tabs[tabIndex] : null
    readonly property var pane: tab && tab.active ? tab.active : null
    readonly property FolderModel folder: pane ? pane.folder : idleFolder
    readonly property FileList files: pane ? pane.files : idleFiles
    // Icon of the trash (full or empty): the sidebar reads its places again when the state changes
    property bool trashFull: Fili.trashFull()
    function checkTrash() {
        const full = Fili.trashFull();
        if (full !== trashFull) {
            trashFull = full;
            sidebar.reload();
        }
    }

    // No closing during an operation (copy, move, archive) in any pane: wait or cancel (Esc), because a copy
    // cut short leaves half-written files
    readonly property bool working: win.tabs.some(t => t.leaves.some(v => v.folder.busy)) || win.tasks.length > 0
    function refuseClose() {
        win.notice = Fili.tr("An operation is in progress: wait for it to finish, or cancel it (Esc), before closing.");
        noticeTimer.restart();
    }
    function quit() {
        if (working)
            refuseClose();
        else
            Qt.quit();
    }
    onClosing: close => {
        if (working) {
            close.accepted = false;
            refuseClose();
        }
    }
    // Transient message (volumes): cleared after 6 s
    property string notice: ""
    Timer { id: noticeTimer; interval: 6000; onTriggered: win.notice = "" }
    Connections {
        target: Fili
        function onMounted(path) {
            win.open(path);
        }
        // A network folder of a favorite or a recent was reconnected: it can be opened now
        function onReconnected(path) {
            win.open(path);
        }
        // No password is kept for this server, or it was refused: Connect to Server opens with the address filled in
        function onCredentialsNeeded(uri) {
            connectBox.open(uri);
        }
        // The shares of a server, shown as folders; opening one connects it
        function onSharesListed(base, name, names) {
            win.nearby = false;
            win.folder.showShares(name, base, names);
            win.files.select(0);
            win.files.focusList();
        }
        function onVolumeError(message) {
            win.notice = message;
            noticeTimer.restart();
        }
    }
    // A volume plugged in or a trash emptied elsewhere: read the places again when coming back to the window
    onActiveChanged: if (active) sidebar.reload()

    function show(row) {
        if (row >= 0)
            win.files.select(row);
    }
    // "Nearby" (proximity sharing) replaces the file list; any change of folder closes it
    // The "Network" place of the sidebar is shown (results view)
    readonly property bool networkView: win.folder.results === Fili.tr("Network")
    property bool nearby: false
    property string nearbyFrom: ""
    // Disk Usage (UsageView.qml) replaces the file list, like Nearby: the place "usage:" measures the home folder, View >
    // Disk Usage… (Ctrl+Shift+U) the folder shown; any change of folder closes it
    property bool usage: false
    property string usageFrom: ""
    function showDiskUsage(path) {
        nearby = false;
        usageFrom = win.folder.shown;
        usage = true;
        diskUsage.open(path);
    }
    function open(path) {
        // A folder of a share that is not mounted any more (favorite, recent): reconnect it first (reconnected opens it)
        if (Fili.reconnect(path))
            return;
        // A network address typed in the path bar or given to ctl: a server lists its shares, a share is connected
        if (path.startsWith("smb://")) {
            if (/^smb:\/\/[^\/]+\/?$/.test(path))
                Fili.listShares(path, path.replace(/^smb:\/\/(.*@)?/, "").replace(/\/$/, ""));
            else
                Fili.connectServer(path, "", "", false);
            return;
        }
        if (path === "nearby:") {
            if (picking)
                return;
            usage = false;
            nearbyFrom = win.folder.shown;
            nearby = true;
            nearbyView.forceActiveFocus();
            return;
        }
        if (path === "usage:") {
            if (picking)
                return;
            showDiskUsage(Fili.home());
            return;
        }
        nearby = false;
        usage = false;
        if (path === "network:") {
            win.folder.showNetwork(Fili.tr("Network"));
            win.files.select(0);
            win.files.focusList();
            return;
        }
        const row = win.folder.go(path);
        if (row >= 0 || win.folder.error === "") {
            pathBar.editing = false;
            show(row);
            win.files.focusList();
        }
    }

    // Context for the assistant (fili-context): folder and selection, written at every change (batched)
    Timer {
        id: contextTimer
        interval: 150
        onTriggered: Fili.publishContext(win.folder.path, Object.keys(win.files.selected).join("\n"), win.folder.results, win.disabledNow)
    }
    // Menu commands that are impossible now (nothing selected, dialog open...): published so that the fili-bar greys them out
    readonly property string disabledNow: Object.keys(menuActions).filter(k => !menuActions[k].enabled).sort().join(",")
    onDisabledNowChanged: contextTimer.restart()
    Connections {
        target: win.files
        function onSelectedChanged() { contextTimer.restart(); }
    }
    Connections {
        target: win.folder
        function onChanged() { contextTimer.restart(); }
    }
    // Commands of the assistant (fili-file ctl): go to a place, show results
    Connections {
        target: Fili
        function onCommand(id, verb, arg, body) {
            Fili.reply(id, JSON.stringify(win.runCommand(verb, arg, body)));
        }
    }
    Component.onDestruction: Fili.publishContext("", "", "", "")

    // First folder: at once, or when the spare is claimed (the arguments of the launch are known then)
    function start() {
        nameInput.text = Fili.pickName();
        show(win.folder.go(Fili.startPath()));
        if (!win.picking && Fili.startPlain())
            win.restorePinned();
        if (win.pickKind === "save") {
            nameInput.forceActiveFocus();
            nameInput.selectAll();
        } else {
            win.files.focusList();
        }
        if (Fili.startInfo())
            showInfo();
    }
    // A spare reads the default folder while it waits: the claim then finds it listed (same folder: nothing to read again)
    Component.onCompleted: {
        win.tabs = [win.makeTab("")];
        win.selectTab(0);
        if (warm)
            win.folder.go(Fili.startPath());
        else
            win.start();
    }
    Connections {
        target: Fili
        function onClaimed() {
            win.start();
            win.warm = false;
        }
    }

    Shortcut { sequence: "Ctrl+["; onActivated: win.show(win.folder.back()) }
    Shortcut { sequence: "Ctrl+]"; onActivated: win.show(win.folder.forward()) }


    // Selected items (the ones you see highlighted): file commands target them, and are greyed out without them.
    // A row that is only "current" (after a click on the empty space) is not a target.
    readonly property int selCount: Object.keys(win.files.selected).length
    // Commands of the menu bar (exposed to the global menu of the fili-bar through AT-SPI); each shortcut lives here, once
    readonly property bool canAct: !win.typing && !win.picking && !win.nearby && !win.usage
    Action { id: aNewFolder; text: Fili.tr("New Folder"); shortcut: "Ctrl+Shift+N"; enabled: win.canAct && !win.folder.inTrash; onTriggered: win.newFolder() }
    Action { id: aNewFile; text: Fili.tr("New File"); shortcut: "Ctrl+Alt+N"; enabled: win.canAct && !win.folder.inTrash; onTriggered: win.newFile() }
    Action { id: aOpen; text: Fili.tr("Open"); enabled: win.canAct && win.selCount === 1; onTriggered: win.show(win.folder.activate(win.files.currentIndex)) }
    // Space: quick look (quicklook script; started again on the same file, it closes). Disabled while typing the
    // beginning of a name on the keyboard ("my file"): the space is then a letter.
    Action { id: aQuickLook; text: Fili.tr("Quick Look"); shortcut: "Space"; enabled: !win.typing && !win.nearby && !win.quickLookOpen && win.files.typed === "" && win.selCount > 0; onTriggered: win.quickLook() }
    Action { id: aPrint; text: Fili.tr("Print…"); shortcut: "Ctrl+P"; enabled: win.canAct && !win.folder.inTrash && !win.picking && win.shareable().length > 0; onTriggered: win.printSelection() }
    Action { id: aInfo; text: Fili.tr("Get Info"); shortcut: "Ctrl+I"; enabled: win.canAct; onTriggered: win.showInfo() }
    Action { id: aTrash; text: Fili.tr("Move to Trash"); shortcut: "Delete"; enabled: win.canAct && !win.folder.inTrash && win.selCount > 0; onTriggered: win.trashSelection() }
    Action { id: aPutBack; text: Fili.tr("Put Back"); enabled: win.canAct && win.folder.inTrash && win.selCount > 0; onTriggered: win.putBack() }
    Action { id: aEmpty; text: Fili.tr("Empty Trash"); shortcut: "Ctrl+Shift+Delete"; enabled: !win.typing && win.folder.inTrash; onTriggered: win.askEmpty() }
    Action { id: aAbout; text: Fili.tr("About Casier"); onTriggered: win.showAbout() }
    // Ctrl+W closes the tab, and the window when there is only one left
    Action { id: aClose; text: Fili.tr("Close"); shortcut: "Ctrl+W"; onTriggered: win.closeCurrent() }
    Action { id: aNewTab; text: Fili.tr("New Tab"); shortcut: "Ctrl+T"; enabled: !win.picking; onTriggered: win.newTab() }
    Action { id: aPinTab; text: Fili.tr("Pin Tab"); checkable: true; checked: win.tab !== null && win.tab.pinned; enabled: !win.picking; onTriggered: win.pinTab(win.tabIndex, !win.tab.pinned) }
    Action { id: aCloseOtherTabs; text: Fili.tr("Close Other Tabs"); enabled: !win.picking && win.tabs.some(t => t !== win.tab && !t.pinned); onTriggered: win.closeOtherTabs(win.tabIndex) }
    Action { id: aCloseTabsRight; text: Fili.tr("Close Tabs to the Right"); enabled: !win.picking && win.tabs.some((t, i) => i > win.tabIndex && !t.pinned); onTriggered: win.closeTabsRight(win.tabIndex) }
    Action { id: aDetachTab; text: Fili.tr("Move Tab to New Window"); enabled: !win.picking && win.tabs.length > 1; onTriggered: win.detachTab(win.tabIndex) }
    // Panes of the tab shown (beside one another, each on its own folder)
    readonly property bool panes: win.tab !== null && win.tab.leaves.length > 1
    Action { id: aSplitRight; text: Fili.tr("Split Right"); shortcut: "Ctrl+Shift+D"; enabled: !win.picking && win.pane !== null; onTriggered: win.splitPane(win.pane, "right") }
    Action { id: aSplitDown; text: Fili.tr("Split Down"); shortcut: "Ctrl+Shift+E"; enabled: !win.picking && win.pane !== null; onTriggered: win.splitPane(win.pane, "down") }
    Action { id: aClosePane; text: Fili.tr("Close Pane"); enabled: win.panes; onTriggered: win.closePane(win.pane) }
    Action { id: aZoomPane; text: Fili.tr("Zoom Pane"); shortcut: "Ctrl+Shift+Return"; checkable: true; checked: win.tab !== null && win.tab.zoomed; enabled: win.panes; onTriggered: win.tab.toggleZoom() }
    Action { id: aPaneLeft; text: Fili.tr("Focus Pane on the Left"); shortcut: "Ctrl+Alt+Left"; enabled: win.panes; onTriggered: win.tab.focusTowards("left") }
    Action { id: aPaneRight; text: Fili.tr("Focus Pane on the Right"); shortcut: "Ctrl+Alt+Right"; enabled: win.panes; onTriggered: win.tab.focusTowards("right") }
    Action { id: aPaneUp; text: Fili.tr("Focus Pane Above"); shortcut: "Ctrl+Alt+Up"; enabled: win.panes; onTriggered: win.tab.focusTowards("up") }
    Action { id: aPaneDown; text: Fili.tr("Focus Pane Below"); shortcut: "Ctrl+Alt+Down"; enabled: win.panes; onTriggered: win.tab.focusTowards("down") }
    Action { id: aNextTab; text: Fili.tr("Show Next Tab"); shortcut: "Ctrl+Tab"; enabled: win.tabs.length > 1; onTriggered: win.switchTab((win.tabIndex + 1) % win.tabs.length) }
    Action { id: aPrevTab; text: Fili.tr("Show Previous Tab"); shortcut: "Ctrl+Shift+Tab"; enabled: win.tabs.length > 1; onTriggered: win.switchTab((win.tabIndex + win.tabs.length - 1) % win.tabs.length) }
    Action { id: aQuit; text: Fili.tr("Quit"); shortcut: "Ctrl+Q"; onTriggered: win.quit() }
    Action { id: aUndo; text: Fili.tr("Undo"); shortcut: "Ctrl+Z"; enabled: win.canAct; onTriggered: win.folder.undo() }
    Action { id: aCut; text: Fili.tr("Cut"); shortcut: "Ctrl+X"; enabled: win.canAct && !win.folder.inTrash && win.selCount > 0; onTriggered: win.folder.cut(win.files.targetsText()) }
    // While Quick Look is open, Copy and Select All act on its text (PDF, text file, listing)
    Action { id: aCopy; text: Fili.tr("Copy"); shortcut: "Ctrl+C"; enabled: win.quickLookOpen ? win.quickLookSelectable : win.canAct && win.selCount > 0; onTriggered: win.quickLookOpen ? quickLookLoader.item.copySelection() : win.folder.copy(win.files.targetsText()) }
    Action { id: aPaste; text: Fili.tr("Paste"); shortcut: "Ctrl+V"; enabled: win.canAct && !win.folder.inTrash; onTriggered: win.folder.paste() }
    Action { id: aDuplicate; text: Fili.tr("Duplicate"); shortcut: "Ctrl+D"; enabled: win.canAct && !win.folder.inTrash && win.selCount > 0; onTriggered: win.folder.duplicate(win.files.targetsText()) }
    // F2: rename in place; with several items selected, bulk rename
    Action { id: aRename; text: Fili.tr("Rename"); shortcut: "F2"; enabled: win.canAct && !win.folder.inTrash && win.selCount > 0; onTriggered: Object.keys(win.files.selected).length > 1 ? bulkBox.open() : win.files.startRename() }
    Action { id: aBulk; text: Fili.tr("Rename Items…"); enabled: win.canAct && !win.folder.inTrash && Object.keys(win.files.selected).length > 1; onTriggered: bulkBox.open() }
    Action { id: aSelectAll; text: Fili.tr("Select All"); shortcut: "Ctrl+A"; enabled: win.quickLookOpen ? win.quickLookSelectable : win.canAct; onTriggered: win.quickLookOpen ? quickLookLoader.item.selectAll() : win.files.selectAll() }
    Action { id: aInvert; text: Fili.tr("Invert Selection"); shortcut: "Ctrl+Shift+I"; enabled: win.canAct; onTriggered: win.files.invertSelection() }
    Action { id: aMatch; text: Fili.tr("Select Matching…"); shortcut: "Ctrl+Shift+M"; enabled: win.canAct && !win.picking; onTriggered: matchBox.open() }
    Action { id: aSameKind; text: Fili.tr("Select Same Kind"); enabled: win.canAct && win.selCount > 0; onTriggered: win.files.selectPaths(win.folder.sameKind(win.files.targetsText()).split("\n")) }
    Action { id: aTerminal; text: Fili.tr("Open Terminal Here"); shortcut: "Ctrl+Alt+T"; enabled: win.canAct && !win.folder.inTrash; onTriggered: win.folder.terminal(win.files.targets().length === 1 ? win.files.targets()[0] : "") }
    Action { id: aList; text: Fili.tr("View as List"); shortcut: "Ctrl+1"; checkable: true; checked: win.files.viewMode === "list"; onTriggered: win.files.setViewMode("list") }
    Action { id: aGrid; text: Fili.tr("View as Icons"); shortcut: "Ctrl+2"; checkable: true; checked: win.files.tiles; onTriggered: win.files.setViewMode("grid") }
    Action { id: aColumns; text: Fili.tr("View as Columns"); shortcut: "Ctrl+3"; checkable: true; checked: win.files.viewMode === "columns"; onTriggered: win.files.setViewMode("columns") }
    Action { id: aCopyPath; text: Fili.tr("Copy Full Path"); shortcut: "Ctrl+Shift+C"; enabled: win.canAct && win.selCount > 0; onTriggered: win.copyAs("path") }
    Action { id: aCopyName; text: Fili.tr("Copy Name"); shortcut: "Ctrl+Alt+C"; enabled: win.canAct && win.selCount > 0; onTriggered: win.copyAs("name") }
    Action { id: aCopyStem; text: Fili.tr("Copy Name Without Extension"); enabled: win.canAct && win.selCount > 0; onTriggered: win.copyAs("stem") }
    Action { id: aCopyParent; text: Fili.tr("Copy Parent Folder"); enabled: win.canAct && win.selCount > 0; onTriggered: win.copyAs("parent") }
    Action { id: aPreview; text: Fili.tr("Show Preview"); shortcut: "Ctrl+Shift+P"; checkable: true; checked: win.previewOn; enabled: !win.picking; onTriggered: win.togglePreview() }
    // The sidebar folds to a rail of icons below 900 px, or when the user chooses (kept between launches)
    FiliSidebarState { id: sideState; windowWidth: win.width }
    Action { id: aSidebar; text: Fili.tr("Fold Sidebar to Icons"); shortcut: "Ctrl+B"; enabled: !win.typing; onTriggered: sideState.toggle() }
    Action { id: aHeader; text: Fili.tr("Show Header"); checkable: true; checked: win.showHeader; onTriggered: win.showHeader = !win.showHeader }
    Action { id: aDebug; text: Fili.tr("Debug Logs"); shortcut: "Ctrl+Shift+L"; onTriggered: debug.open = !debug.open }
    Action { id: aFooter; text: Fili.tr("Show Status Bar"); checkable: true; checked: win.showFooter; onTriggered: win.showFooter = !win.showFooter }
    Action { id: aWindowButtons; text: Fili.tr("Show Window Buttons"); checkable: true; checked: win.windowButtons; onTriggered: win.toggleWindowButtons() }
    Action { id: aWindowPanel; text: Fili.tr("Window Actions…"); shortcut: "Ctrl+Shift+W"; enabled: win.windowButtons && !win.typing; onTriggered: windowPanel.visible ? windowPanel.close() : windowPanel.open() }
    Action { id: aHidden; text: Fili.tr("Show Hidden Files"); shortcut: "Ctrl+H"; checkable: true; checked: win.folder.showHidden; onTriggered: win.show(win.folder.toggleHidden(win.files.currentIndex)) }
    Action { id: aRefresh; text: Fili.tr("Reload"); shortcut: "F5"; onTriggered: win.show(win.folder.refresh(win.files.currentIndex)) }
    Action { id: aRefreshAlt; shortcut: "Ctrl+R"; onTriggered: win.show(win.folder.refresh(win.files.currentIndex)) }
    Action { id: aDiskUsage; text: Fili.tr("Disk Usage…"); shortcut: "Ctrl+Shift+U"; enabled: win.canAct || win.usage; onTriggered: win.showDiskUsage(win.usage ? diskUsage.root : win.folder.shown) }
    Action { id: aBack; text: Fili.tr("Back"); shortcut: "Alt+Left"; enabled: win.folder.canBack; onTriggered: win.show(win.folder.back()) }
    Action { id: aForward; text: Fili.tr("Forward"); shortcut: "Alt+Right"; enabled: win.folder.canForward; onTriggered: win.show(win.folder.forward()) }
    Action { id: aUp; text: Fili.tr("Enclosing Folder"); shortcut: "Alt+Up"; onTriggered: win.show(win.folder.up()) }
    // A favorite moves inside its section of the sidebar. The shortcut only acts while the sidebar has the focus; the menu
    // of the bar (the window is then not active) and `ctl` act on the row the keyboard cursor was left on
    Action { id: aFavUp; text: Fili.tr("Move Favorite Up"); shortcut: "Alt+Shift+Up"; enabled: sidebar.canMoveCurrent(-1) && (sidebar.hasFocus || !win.active); onTriggered: sidebar.moveCurrent(-1) }
    Action { id: aFavDown; text: Fili.tr("Move Favorite Down"); shortcut: "Alt+Shift+Down"; enabled: sidebar.canMoveCurrent(1) && (sidebar.hasFocus || !win.active); onTriggered: sidebar.moveCurrent(1) }
    Action { id: aShare; text: Fili.tr("Share…"); enabled: win.hasShare && win.canAct && !win.folder.inTrash && !win.picking && win.shareable().length > 0; onTriggered: shareBox.open(win.shareable()) }
    Action { id: aNearby; text: Fili.tr("Nearby"); shortcut: "Ctrl+Shift+R"; enabled: win.hasShare && !win.picking; onTriggered: win.open("nearby:") }
    Action { id: aPath; text: Fili.tr("Go to Folder…"); shortcut: "Ctrl+L"; onTriggered: pathBar.edit() }
    Action { id: aCompress; text: Fili.tr("Compress…"); enabled: win.hasArchive && win.canAct && !win.folder.inTrash && !win.picking && win.selCount > 0; onTriggered: compressBox.open(win.files.targetsText()) }
    Action { id: aExtract; text: Fili.tr("Extract Here"); enabled: win.hasArchive && win.canAct && !win.folder.inTrash && !win.picking && Object.keys(win.files.selected).length > 0 && win.folder.allArchives(win.files.targetsText()); onTriggered: win.folder.extract(win.files.targetsText(), "") }
    Action { id: aConnect; text: Fili.tr("Connect to Server…"); shortcut: "Ctrl+K"; onTriggered: connectBox.open() }
    // "/" like Ctrl+F (vim, yazi style); without a label: the menu bar only shows Ctrl+F
    Action { id: aSearchSlash; shortcut: "/"; enabled: win.canAct; onTriggered: win.openSearch() }
    Action { id: aSearch; text: Fili.tr("Search"); shortcut: "Ctrl+F"; onTriggered: win.openSearch() }

    // `fili-file ctl action NAME`: the fili-bar shows these commands in its menu (dotfiles/config/filigrane/appmenu/fili-file.json,
    // test tests/fili-shell/check-fili-file-menu.py: same names, same shortcuts). A greyed out command does nothing.
    readonly property var menuActions: ({
        "new-folder": aNewFolder, "new-file": aNewFile, "open": aOpen, "info": aInfo, "quick-look": aQuickLook, "print": aPrint, "share": aShare, "nearby": aNearby, "trash": aTrash, "put-back": aPutBack, "empty-trash": aEmpty, "close": aClose, "new-tab": aNewTab, "detach-tab": aDetachTab, "pin-tab": aPinTab, "close-other-tabs": aCloseOtherTabs, "close-tabs-right": aCloseTabsRight, "next-tab": aNextTab, "prev-tab": aPrevTab, "split-right": aSplitRight, "split-down": aSplitDown, "close-pane": aClosePane, "zoom-pane": aZoomPane, "pane-left": aPaneLeft, "pane-right": aPaneRight, "pane-up": aPaneUp, "pane-down": aPaneDown, "about": aAbout,
        "undo": aUndo, "cut": aCut, "copy": aCopy, "paste": aPaste, "duplicate": aDuplicate, "compress": aCompress, "extract": aExtract, "rename": aRename, "bulk-rename": aBulk,
        "select-all": aSelectAll, "invert-selection": aInvert, "select-matching": aMatch, "select-same-kind": aSameKind, "terminal": aTerminal, "view-list": aList, "view-icons": aGrid, "view-columns": aColumns, "toggle-hidden": aHidden, "toggle-preview": aPreview, "toggle-header": aHeader, "toggle-sidebar": aSidebar, "toggle-footer": aFooter, "debug": aDebug, "toggle-window-buttons": aWindowButtons, "window-actions": aWindowPanel, "copy-path": aCopyPath, "copy-name": aCopyName, "copy-stem": aCopyStem, "copy-parent": aCopyParent,
        "reload": aRefresh, "back": aBack, "forward": aForward, "up": aUp, "move-favorite-up": aFavUp, "move-favorite-down": aFavDown, "path": aPath, "connect-server": aConnect, "search": aSearch, "disk-usage": aDiskUsage
    })
    // The files of the selection in the Print panel (PDFs, pictures, text files; a folder is not printed)
    function printSelection() {
        const n = Fili.printFiles(win.shareable().join("\n"));
        if (n === 0)
            win.notice = Fili.tr("Nothing to print: select a file.");
    }
    // Files of the selection that can be sent (folders are not sent as they are)
    function shareable() {
        return win.files.targets().filter(p => !win.folder.pathIsDir(p));
    }
    // Copies to the clipboard (text) the path, the name, the name without extension or the parent folder of the selected
    // items, one per line
    function copyAs(kind) {
        const name = p => p.split("/").pop();
        const out = win.files.targets().map(p => {
            if (kind === "name")
                return name(p);
            if (kind === "stem") {
                const n = name(p), i = n.lastIndexOf(".");
                return i > 0 && !win.folder.pathIsDir(p) ? n.slice(0, i) : n;
            }
            if (kind === "parent")
                return p.slice(0, p.lastIndexOf("/")) || "/";
            return p;
        });
        Fili.copyText(out.join("\n"));
    }
    // Tabs: each tab is a split view of folder panes (tabComponent), with its own folders and their history. The tab bar
    // only appears from two tabs on.
    property var tabs: []
    property int tabIndex: 0
    // A tab with one pane on a folder (path: "" leaves it empty, for the start of the window)
    function makeTab(path) {
        const t = tabComponent.createObject(paneStack);
        const v = t.create(paneComponent, {});
        t.start(v);
        if (path)
            v.showRow(v.folder.go(path));
        return t;
    }
    // A folder in a new tab right after the current one (Ctrl+click in the sidebar, middle click, Ctrl+double-click)
    function openInTab(path) {
        // A file dialog has no tabs: the folder opens in place
        if (picking)
            return open(path);
        const t = tabs.slice();
        t.splice(tabIndex + 1, 0, makeTab(path));
        tabs = t;
        selectTab(tabIndex + 1);
    }
    // Show tab i (the others hide, their panes keep their folder)
    function selectTab(i) {
        if (i < 0 || i >= tabs.length)
            return;
        tabIndex = i;
        for (let k = 0; k < tabs.length; ++k) {
            tabs[k].visible = k === i;
            tabs[k].setShown(k === i);
        }
        tabs[i].focusActive();
    }
    function newTab() {
        const t = tabs.slice();
        t.splice(tabIndex + 1, 0, makeTab(folder.shown));
        tabs = t;
        selectTab(tabIndex + 1);
    }
    function switchTab(i) {
        if (i === tabIndex || i < 0 || i >= tabs.length)
            return;
        selectTab(i);
    }
    // Moves tab from to the place to (dragging a tab); the tab shown stays the same
    function moveTab(from, to) {
        if (from === to || from < 0 || to < 0 || from >= tabs.length || to >= tabs.length)
            return;
        const t = tabs.slice();
        const current = t[tabIndex];
        // Pinned tabs stay first: one moves among them, the others after them
        const n = t.filter(x => x.pinned).length;
        to = t[from].pinned ? Math.min(to, n - 1) : Math.max(to, n);
        if (to === from)
            return;
        const moved = t.splice(from, 1)[0];
        t.splice(to, 0, moved);
        tabs = t;
        tabIndex = t.indexOf(current);
    }
    // A tab or a pane with an operation in progress stays: closing it would cut the copy short
    function busyIn(views) {
        if (!views.some(v => v.folder.busy))
            return false;
        refuseClose();
        return true;
    }
    // Detaches tab i into a new Casier window (the folder of its active pane) and closes it here. Returns false if it is the only one.
    function detachTab(i) {
        if (tabs.length < 2 || i < 0 || i >= tabs.length || busyIn(tabs[i].leaves))
            return false;
        Fili.openWindow(tabs[i].active.folder.shown);
        closeTab(i);
        return true;
    }
    function closeTab(i) {
        if (tabs.length < 2 || i < 0 || i >= tabs.length || busyIn(tabs[i].leaves))
            return;
        const t = tabs.slice();
        const gone = t.splice(i, 1)[0];
        // Closing a pinned tab unpins it for the next windows too
        if (gone.pinned)
            storePin(gone.pinnedAt, "");
        const next = Math.min(i === tabIndex ? i : (i < tabIndex ? tabIndex - 1 : tabIndex), t.length - 1);
        tabs = t;
        tabIndex = -1;
        selectTab(next);
        gone.destroy();
    }
    // Ctrl+W: the active pane when the tab has several, else the tab, else the window
    function closeCurrent() {
        if (tab && tab.leaves.length > 1)
            closePane(pane);
        else if (tabs.length > 1)
            closeTab(tabIndex);
        else
            quit();
    }
    // Pinned tabs: first in the row, a pin and no close button, spared by Close Other Tabs and Close Tabs to the Right. A
    // window opened without a folder reopens them: the state file pinned-tabs is shared by the windows, each one adds,
    // moves or removes its own folders in it
    function pinnedStore() {
        const s = Fili.pinnedTabs();
        return s === "" ? [] : s.split("\n");
    }
    function storePin(from, to) {
        let l = pinnedStore();
        const i = from ? l.indexOf(from) : -1;
        if (to && to !== from && l.indexOf(to) >= 0)
            l = l.filter(p => p !== from);
        else if (i >= 0) {
            if (to)
                l[i] = to;
            else
                l.splice(i, 1);
        } else if (to)
            l.push(to);
        Fili.setPinnedTabs(l.join("\n"));
    }
    function pinTab(i, on) {
        const t = tabs[i];
        if (!t || t.pinned === on || picking)
            return;
        const path = t.active.folder.shown;
        t.pinned = on;
        storePin(on ? "" : t.pinnedAt, on ? path : "");
        t.pinnedAt = on ? path : "";
        // To the end of the pinned tabs, or just after them
        const n = tabs.filter(x => x.pinned).length;
        moveTab(i, on ? n - 1 : n);
    }
    // The tabs that are not pinned, but tab i (others) or after it (right); a tab busy with a copy stays
    function closeOtherTabs(i) {
        closeTabsWhere(i, j => j !== i);
    }
    function closeTabsRight(i) {
        closeTabsWhere(i, j => j > i);
    }
    function closeTabsWhere(i, which) {
        const keep = tabs[i], current = tab;
        if (!keep)
            return;
        for (let j = tabs.length - 1; j >= 0; j--)
            if (which(j) && !tabs[j].pinned)
                closeTab(j);
        if (tabs.indexOf(current) < 0)
            switchTab(tabs.indexOf(keep));
    }
    // Startup without a folder: the pinned tabs before the folder opened, or that one of them when it is pinned
    function restorePinned() {
        const list = pinnedStore();
        if (list.length === 0)
            return;
        const plain = tabs[0], here = folder.shown;
        const made = list.map(p => {
            const t = makeTab(p);
            t.pinned = true;
            t.pinnedAt = p;
            return t;
        });
        const at = list.indexOf(here);
        tabs = at >= 0 ? made : made.concat([plain]);
        tabIndex = -1;
        selectTab(at >= 0 ? at : made.length);
        if (at >= 0)
            plain.destroy();
    }
    // The right click on a tab
    function openTabMenu(i, x, y) {
        const t = tabs[i];
        if (!t || picking)
            return;
        menuTab = t;
        const p = menu.mapFromItem(null, x, y);
        menuAt = p;
        menu.open(p.x, p.y, [
            { id: "tab:pin", label: t.pinned ? Fili.tr("Unpin Tab") : Fili.tr("Pin Tab") },
            // A pinned tab is only its icon: the folder's icon, the user's choice
            { id: "tab:icon", label: Fili.tr("Change Icon…"), enabled: t.pinned && tabPath(i) !== "" },
            { separator: true },
            { id: "tab:close", label: Fili.tr("Close Tab"), enabled: tabs.length > 1 },
            { id: "tab:others", label: Fili.tr("Close Other Tabs"), enabled: tabs.some(x => x !== t && !x.pinned) },
            { id: "tab:right", label: Fili.tr("Close Tabs to the Right"), enabled: tabs.some((x, j) => j > i && !x.pinned) }
        ]);
    }
    property var menuTab: null
    // Where the last tab or place menu opened: the icon picker opens there
    // In the menu's coordinates: a theme may inset the content of the window ([decor] window_top, window_frame)
    property point menuAt: Qt.point(0, 0)
    // The icon of a folder (a favorite, a pinned tab): every icon of the kit, searched in a grid
    function openIconPicker(path, x, y) {
        iconPicker.target = path;
        iconPicker.open(x, y, Fili.chosenFolderIcon(path));
    }
    function closePane(v) {
        const t = v ? v.paneTab : null;
        if (!t || t.leaves.length < 2 || busyIn([v]))
            return false;
        t.remove(v);
        t.focusActive();
        return true;
    }
    // A new pane beside v (right of it or below it) on the same folder, with the keyboard
    function splitPane(v, dir) {
        const t = v ? v.paneTab : null;
        if (!t || picking)
            return null;
        t.setActive(v);
        const n = t.create(paneComponent, {});
        if (n.folder.showHidden !== v.folder.showHidden)
            n.folder.toggleHidden(-1);
        n.files.viewMode = v.files.viewMode;
        t.insert(n, dir);
        n.showRow(n.folder.go(v.folder.shown));
        n.files.focusList();
        return n;
    }
    // The active pane changed (click, keys, a pane closed): what the window shows of it follows
    onPaneChanged: paneFocused(pane)
    function paneFocused(v) {
        if (!v || v !== pane)
            return;
        nearby = false;
        usage = false;
        pathBar.editing = false;
        folder.syncShared();
        folder.refreshPaste();
        tasks = JSON.parse(folder.tasks());
        contextTimer.restart();
    }
    // Something changed in the folder of a pane (any pane): the trash icon, and the shared undo of the active one
    function paneTouched(v) {
        checkTrash();
        if (v !== pane)
            folder.syncShared();
    }

    // Panes moved with the mouse, by the grip of their tools. Where one goes depends on the point it is let go at
    // (window coordinates):
    //  - a pane of the tab shown: on the side of it nearest to the pointer (the two share its place), or, in its middle,
    //    exchanged with it
    //  - a tab of the row: beside that tab's active pane; the end of the row (or the band shown when the row is hidden): a new tab
    //  - outside the window: a window of its own
    // `paneDrag` is the pane being dragged (null: none), `dropAt` the target under the pointer meanwhile, drawn by paneDrop
    property var paneDrag: null
    property var dropAt: null
    property point dragPoint: Qt.point(0, 0)
    function paneTargetAt(x, y, middle) {
        if (!tab)
            return null;
        const p = paneStack.mapFromItem(null, x, y);
        const at = tab.paneAt(p.x, p.y, middle);
        return at ? { kind: "pane", view: at.view, side: at.side } : null;
    }
    function paneDropAt(v, x, y) {
        const t = tab;
        if (x < 0 || y < 0 || x >= win.width || y >= win.height)
            return t.leaves.length > 1 || tabs.length > 1 ? { kind: "window" } : null;
        if (tabBar.visible) {
            const i = tabBar.indexAt(x, y);
            if (i >= 0) {
                const to = tabs[i];
                return !to ? (t.leaves.length > 1 ? { kind: "new-tab" } : null) : to !== t ? { kind: "tab", tab: to, index: i } : null;
            }
        }
        if (paneDrop.onBand(x, y))
            return { kind: "new-tab" };
        const p = paneTargetAt(x, y, true);
        return p && p.view !== v ? p : null;
    }
    function paneDragMoved(v, x, y) {
        paneDrag = v;
        dragPoint = Qt.point(x, y);
        dropAt = paneDropAt(v, x, y);
        tabBar.dropTarget = dropAt && dropAt.kind === "tab" ? dropAt.index : dropAt && dropAt.kind === "new-tab" ? tabs.length : -1;
    }
    function paneDragCanceled() {
        paneDrag = null;
        dropAt = null;
        tabBar.dropTarget = -1;
    }
    function paneDragEnded(v) {
        const d = dropAt;
        paneDragCanceled();
        if (d)
            dropPane(v, d);
        else if (tab)
            tab.focusActive();
    }
    // Move a pane of the tab shown where it was let go; its folder and history go with it
    function dropPane(v, d) {
        const t = tab;
        if (!t || t.leaves.indexOf(v) < 0)
            return;
        if (d.kind === "pane") {
            if (d.side === "middle")
                t.swapViews(v, d.view);
            else if (t.take(v))
                t.graft({ view: v }, d.view, d.side);
            return;
        }
        if (d.kind === "window") {
            if (busyIn([v]))
                return;
            Fili.openWindow(v.folder.shown);
            if (t.leaves.length > 1)
                closePane(v);
            else
                closeTab(tabIndex);
            return;
        }
        let to = d.kind === "tab" ? d.tab : null;
        const single = t.leaves.length <= 1;
        if ((!to && single) || to === t)
            return;
        if (!single)
            t.take(v);
        const list = tabs.slice();
        if (!to) {
            to = tabComponent.createObject(paneStack);
            to.start(v);
            list.push(to);
        } else {
            to.graft({ view: v }, to.active, "right");
        }
        // A tab whose only pane left goes away, without its pane
        if (single) {
            list.splice(list.indexOf(t), 1);
            t.root = null;
            t.destroy();
        }
        tabs = list;
        tabIndex = -1;
        selectTab(list.indexOf(to));
    }
    // A tab of the row dragged over the panes of the tab shown (another one): where it would join it
    function tabDropAt(index, x, y) {
        const from = tabs[index];
        return !from || from === tab ? null : paneTargetAt(x, y, false);
    }
    // A tab let go over the panes of the tab shown: its panes join it, beside the pane under the pointer. Else the row
    // detaches it as before
    function tabDropInto(index, x, y) {
        const d = tabDropAt(index, x, y);
        if (!d)
            return false;
        const from = tabs[index], to = tab;
        const root = from.root;
        from.root = null;
        to.graft(root, d.view, d.side);
        const list = tabs.filter(x => x !== from);
        from.destroy();
        tabs = list;
        tabIndex = -1;
        selectTab(list.indexOf(to));
        return true;
    }
    // Preview panel (choice kept in the user's state)
    property bool previewOn: Fili.previewShown()
    // Chosen width of the preview panel (drag its left edge; double click: 300), kept in the state. The panel
    // shrinks it if the window lacks room.
    readonly property int previewDefault: 300
    property real previewWidth: {
        const v = parseInt(Fili.uiState("preview"));
        return v >= 160 ? Math.min(v, 900) : previewDefault;
    }
    // px <= 0: default width; save=false during the drag
    function setPreviewWidth(px, save) {
        previewWidth = px > 0 ? Math.max(160, Math.min(900, Math.round(px))) : previewDefault;
        if (save !== false)
            Fili.setUiState("preview", px > 0 ? String(previewWidth) : "");
    }
    // Header (toolbar): hidden when headless (Settings > Appearance, [window] header, --no-header); the search (Ctrl+F)
    // shows it while it is used, Esc hides it again. The menu entry "Show Header" changes it for this window only
    property bool showHeader: Fili.header()
    // Footer (status bar), same rule: hidden when the setting says so, but shown while it has something to say (an
    // operation, an error or notice, a path being typed, the task list, search results, the file chooser)
    property bool showFooter: Fili.footer()
    readonly property bool footerShown: showFooter || statusbar.message || pathBar.editing || tasksList.shown && tasks.length > 0 || searchLabel !== "" || picking
    property bool searchOpen: false
    // Settings > Appearance (fili-theme header on|off) applies to the windows already open
    Connections {
        target: Fili
        function onThemeChanged() {
            win.showHeader = Fili.header();
            win.showFooter = Fili.footer();
        }
    }
    readonly property bool headerShown: showHeader || searchOpen || searchInput.text !== ""
    function openSearch() {
        searchOpen = true;
        searchInput.focusField();
    }
    property bool windowButtons: Fili.windowButtons()
    function toggleWindowButtons() {
        windowButtons = !windowButtons;
        Fili.setWindowButtons(windowButtons);
    }
    function togglePreview() {
        previewOn = !previewOn;
        Fili.setPreviewShown(previewOn);
    }
    // Triggers a menu command; returns {ok} or {ok:false, error} (unknown, disabled). With an argument
    // (ctl action NAME ARG), the commands with a dialog skip it: rename NAME, select-matching PATTERN, compress NAME[.zip|.7z|
    // .tar.gz|.tar.xz|.tar.zst], extract PASSWORD, new-folder NAME, new-file NAME, search TEXT, path PATH
    function runAction(name, arg) {
        const a = menuActions[name];
        if (!a)
            return { ok: false, error: "unknown action: " + name + " (fili-file ctl actions lists them)" };
        if (!a.enabled)
            return { ok: false, error: "action disabled now: " + name + (win.typing ? " (a dialog or a text field is active)" : "") };
        if (arg === undefined || arg === "") {
            a.trigger();
            return { ok: true };
        }
        win.folder.clearError();
        const failed = () => ({ ok: false, error: win.folder.error || (name + " failed") });
        const t = win.files.targets();
        switch (name) {
        case "rename": {
            if (t.length !== 1)
                return { ok: false, error: "rename NAME needs exactly one selected item (" + t.length + " selected)" };
            const r = win.folder.rename(t[0], arg);
            if (r < 0)
                return failed();
            win.files.select(r);
            return { ok: true };
        }
        case "new-folder":
        case "new-file": {
            const row = name === "new-file" ? win.folder.newFile() : win.folder.newFolder();
            if (row < 0)
                return failed();
            const r = win.folder.rename(win.folder.pathAt(row), arg);
            if (r < 0)
                return failed();
            win.files.select(r);
            return { ok: true };
        }
        case "select-matching": {
            const list = win.folder.matching(arg).split("\n").filter(p => p !== "");
            win.files.selectPaths(list);
            return { ok: true, selected: list.length };
        }
        case "compress": {
            const m = /^(.*)\.(zip|7z|tar\.gz|tar\.xz|tar\.zst)$/.exec(arg);
            win.folder.compress(win.files.targetsText(), m ? m[1] : arg, m ? m[2] : "zip", "normal", false, "");
            return win.folder.error === "" ? { ok: true } : failed();
        }
        case "extract":
            win.folder.extract(win.files.targetsText(), arg);
            return win.folder.error === "" ? { ok: true } : failed();
        case "search":
            searchInput.text = arg;
            return { ok: true, filter: win.folder.filter };
        case "path":
            return runCommand("goto", arg, "");
        }
        return { ok: false, error: name + " takes no argument" };
    }
    // Go to a path; a file is selected in its folder
    function gotoPath(path) {
        win.open(path);
        return win.folder.error === "" ? { ok: true } : { ok: false, error: win.folder.error };
    }
    // Show an item (folder included) in its parent folder, selected
    function reveal(path) {
        const parent = path.replace(/\/[^\/]*\/?$/, "") || "/";
        const r = gotoPath(parent);
        if (!r.ok)
            return r;
        if (!win.folder.has(path))
            return { ok: false, error: "not found in " + parent + ": " + path };
        win.files.selectPaths([path]);
        win.files.focusList();
        return { ok: true };
    }
    // Selection: set (list in the body), add, none, pattern (pattern as argument); returns the number selected and the missing paths
    function selectCommand(mode, arg, body) {
        const list = body.split("\n").filter(p => p !== "");
        const missing = list.filter(p => !win.folder.has(p));
        if (mode === "none") {
            win.files.selectPaths([]);
        } else if (mode === "pattern") {
            win.files.selectPaths(win.folder.matching(arg).split("\n"));
        } else if (mode === "add") {
            win.files.selectPaths(Object.keys(win.files.selected).concat(list.filter(p => win.folder.has(p))));
        } else if (mode === "set") {
            win.files.selectPaths(list.filter(p => win.folder.has(p)));
        } else {
            return { ok: false, error: "unknown selection mode: " + mode };
        }
        // Like a click: the current row is the first one selected (Open, Quick Look... start from it)
        const first = Object.keys(win.files.selected)[0];
        if (first !== undefined) {
            const row = win.folder.rowOf(first.split("/").pop());
            if (row >= 0)
                win.files.active.currentIndex = row;
        }
        const n = Object.keys(win.files.selected).length;
        if (missing.length > 0)
            return { ok: false, error: "not in the folder shown (" + win.folder.shown + "): " + missing.slice(0, 5).join(", ") + (missing.length > 5 ? " …" : ""), selected: n };
        return { ok: true, selected: n };
    }
    // Widths: column NAME PX|reset (size, modified, kind, created, permissions, owner), preview PX|reset. Same
    // functions as dragging the edges; PX is bounded (column 56 to 600, preview 160 to 900)
    function widthCommand(arg) {
        const parts = arg.split("\t");
        const usage = { ok: false, error: "usage: width column NAME PX|reset | width preview PX|reset" };
        const value = v => v === "reset" ? 0 : /^\d+$/.test(v) ? parseInt(v) : -1;
        if (parts[0] === "preview" && parts.length === 2 && value(parts[1]) >= 0) {
            win.setPreviewWidth(value(parts[1]));
            return { ok: true, width: win.previewWidth };
        }
        if (parts[0] === "column" && parts.length === 3 && value(parts[2]) >= 0) {
            const col = win.files.allColumns.find(c => c.key === parts[1]);
            if (!col)
                return { ok: false, error: "unknown column: " + parts[1] + " (" + win.files.allColumns.map(c => c.key).join(", ") + ")" };
            win.files.setColWidth(col.key, value(parts[2]));
            return { ok: true, width: win.files.baseWidth(col) };
        }
        return usage;
    }
    function onOff(arg) {
        return arg === "on" ? true : arg === "off" ? false : undefined;
    }
    readonly property var sortKeys: ({ name: 0, size: 1, modified: 2, kind: 3, created: 4, permissions: 5, owner: 6 })
    function tabCommand(arg) {
        const parts = arg.split("\t");
        const n = parts.length > 1 && /^\d+$/.test(parts[1]) ? parseInt(parts[1]) : -1;
        switch (parts[0]) {
        case "new":
            if (picking)
                return { ok: false, error: "no tabs in the file picker" };
            newTab();
            return parts[1] ? gotoPath(parts[1]) : { ok: true };
        case "close": {
            const i = parts.length > 1 ? n : tabIndex;
            if (i < 0 || i >= tabs.length)
                return { ok: false, error: "no such tab: " + (parts[1] || "") + " (0.." + (tabs.length - 1) + ")" };
            if (tabs.length < 2)
                return { ok: false, error: "last tab (the window stays open)" };
            closeTab(i);
            return { ok: true };
        }
        case "detach": {
            const i = parts.length > 1 ? n : tabIndex;
            if (i < 0 || i >= tabs.length)
                return { ok: false, error: "no such tab: " + (parts[1] || "") + " (0.." + (tabs.length - 1) + ")" };
            if (!detachTab(i))
                return { ok: false, error: "last tab: nothing to detach" };
            return { ok: true };
        }
        case "move": {
            const to = parts.length > 2 && /^\d+$/.test(parts[2]) ? parseInt(parts[2]) : -1;
            if (n < 0 || n >= tabs.length || to < 0 || to >= tabs.length)
                return { ok: false, error: "no such tab (0.." + (tabs.length - 1) + "): tab move FROM TO" };
            moveTab(n, to);
            return { ok: true };
        }
        case "switch":
            if (n < 0 || n >= tabs.length)
                return { ok: false, error: "no such tab: " + (parts[1] || "") + " (0.." + (tabs.length - 1) + ")" };
            switchTab(n);
            return { ok: true };
        case "pin":
        case "unpin": {
            const i = parts.length > 1 ? n : tabIndex;
            if (i < 0 || i >= tabs.length)
                return { ok: false, error: "no such tab: " + (parts[1] || "") + " (0.." + (tabs.length - 1) + ")" };
            pinTab(i, parts[0] === "pin");
            return { ok: true };
        }
        case "icon": {
            // tab icon N NAME (a FiliIcon) | tab icon N - (back to the folder's own) | tab icon N ? (opens the picker)
            if (n < 0 || n >= tabs.length || parts.length < 3)
                return { ok: false, error: "usage: tab icon N NAME|-|?" };
            if (parts[2] === "?")
                openIconPicker(tabPath(n), tabBar.x, tabBar.y + tabBar.height);
            else if (parts[2] !== "-" && iconPicker.names.indexOf(parts[2]) < 0)
                return { ok: false, error: "no such icon: " + parts[2] };
            else
                Fili.setFolderIcon(tabPath(n), parts[2] === "-" ? "" : parts[2]);
            return { ok: true };
        }
        }
        return { ok: false, error: "usage: tab new [PATH] | close [N] | switch N | move FROM TO | detach [N] | pin [N] | unpin [N] | icon N NAME|-|?" };
    }
    // Answers the open dialog (ctl dialog accept|cancel; for a name conflict also replace|skip|both): accept = the
    // default button, cancel = Esc. The input fields (rename, path) and the context menu cannot be driven from here.
    function dialogCommand(choice) {
        const name = dialogName();
        if (name === "")
            return { ok: false, error: "no dialog open" };
        if (choice !== "accept" && choice !== "cancel" && !(name === "conflict" && ["replace", "skip", "both"].indexOf(choice) >= 0))
            return { ok: false, error: name === "conflict" ? "usage: dialog accept|cancel|replace|skip|both" : "usage: dialog accept|cancel" };
        const accept = choice !== "cancel";
        switch (name) {
        case "conflict":
            conflictBox.choose(choice === "accept" ? "both" : choice);
            return { ok: true };
        case "confirm":
            confirm.visible = false;
            if (accept)
                confirm.action();
            return { ok: true };
        case "match":
            accept ? matchBox.apply() : (matchBox.visible = false);
            return { ok: true };
        case "bulk":
            accept ? bulkBox.apply() : (bulkBox.visible = false);
            return { ok: true };
        case "compress":
            accept ? compressBox.apply() : (compressBox.visible = false);
            return { ok: true };
        case "openwith":
            accept ? openWithBox.apply() : (openWithBox.visible = false);
            return { ok: true };
        case "icons":
            // accept takes the icon highlighted, as Return
            if (accept && iconPicker.highlighted >= 0 && iconPicker.highlighted < iconPicker.shown.length)
                iconPicker.take(iconPicker.shown[iconPicker.highlighted]);
            else
                iconPicker.close();
            return { ok: true };
        case "info":
        case "about":
        case "password":
        case "share":
        case "connect": {
            if (accept)
                return { ok: false, error: "the " + name + " dialog has no default button for ctl (dialog cancel closes it)" };
            const box = { info: infoCard, about: aboutCard, password: passwordBox, share: shareBox, connect: connectBox }[name];
            box.visible = false;
            return { ok: true };
        }
        }
        return { ok: false, error: "the " + name + " field is answered by the user (or use action rename NAME, path PATH...)" };
    }
    // Open dialog, otherwise ""
    function dialogName() {
        const open = { menu: menu.visible, confirm: confirm.visible, info: infoCard.visible, match: matchBox.visible, bulk: bulkBox.visible, conflict: conflictBox.visible, compress: compressBox.visible, openwith: openWithBox.visible, password: passwordBox.visible, share: shareBox.visible, connect: connectBox.visible, about: aboutCard.visible, icons: iconPicker.visible };
        for (const k in open)
            if (open[k])
                return k;
        return win.files.editing ? "rename" : pathBar.editing ? "path" : "";
    }
    // State of the window for ctl state
    function stateObject() {
        const tabs = win.tabs.map(t => ({ path: t.active ? t.active.folder.shown : "", panes: t.leaves.map(v => v.folder.shown), active: t.leaves.indexOf(t.active) }));
        return {
            ok: true,
            state: {
                pid: Fili.pid(),
                location: win.folder.shown,
                results: win.folder.results,
                in_trash: win.folder.inTrash,
                tab: tabIndex,
                tabs: tabs.map(t => t.path),
                pinned: win.tabs.map((t, i) => t.pinned ? i : -1).filter(i => i >= 0),
                // What the tab row shows: a pinned tab is compact, its icon only
                tab_bar: tabBar.model.map(m => ({ label: m.label, icon: m.icon || "", compact: !!m.compact })),
                icon_picker: iconPicker.visible ? { target: iconPicker.target, icons: iconPicker.names.length, shown: iconPicker.shown.length } : null,
                panes: tabs[tabIndex] ? tabs[tabIndex].panes : [],
                pane: tabs[tabIndex] ? tabs[tabIndex].active : 0,
                selection: Object.keys(win.files.selected),
                pick_name: picking && pickKind === "save" ? nameInput.text : null,
                view: win.files.tiles ? "icons" : win.files.viewMode === "columns" ? "columns" : "list",
                hidden_shown: win.folder.showHidden,
                filter: win.folder.filter,
                sort: Object.keys(sortKeys).find(k => sortKeys[k] === win.folder.sortKey) + (win.folder.sortDesc ? " desc" : " asc"),
                preview: win.previewOn,
                preview_width: win.previewWidth,
                column_widths: win.files.colWidths,
                tasks: win.tasks,
                dialog: dialogName(),
                notice: win.notice,
                busy: win.working,
                can_act: win.canAct,
                disk_usage: win.usage ? { root: diskUsage.root, level: diskUsage.rel, scanning: diskUsage.scanning, files: diskUsage.files, tiles: diskUsage.items.length, marked: diskUsage.markedList } : null
            }
        };
    }
    // Menu commands with label, shortcut and state (enabled now or not)
    function actionList() {
        return {
            ok: true,
            actions: Object.keys(menuActions).map(k => ({ name: k, label: menuActions[k].text, keys: String(menuActions[k].shortcut || ""), enabled: menuActions[k].enabled }))
        };
    }
    function runCommand(verb, arg, body) {
        switch (verb) {
        case "goto":
            return gotoPath(arg);
        case "reveal":
            return reveal(arg);
        case "show":
            win.folder.showResults(arg, body);
            win.files.select(0);
            win.files.focusList();
            return { ok: true };
        case "action": {
            const at = arg.indexOf("\t");
            return at < 0 ? runAction(arg) : runAction(arg.slice(0, at), arg.slice(at + 1));
        }
        case "state":
            return stateObject();
        case "actions":
            return actionList();
        case "select": {
            const at = arg.indexOf("\t");
            return selectCommand(at < 0 ? arg : arg.slice(0, at), at < 0 ? "" : arg.slice(at + 1), body);
        }
        case "tab":
            return tabCommand(arg);
        case "dialog":
            return dialogCommand(arg);
        case "width":
            return widthCommand(arg);
        case "view":
            if (arg !== "list" && arg !== "icons" && arg !== "columns")
                return { ok: false, error: "usage: view list|icons|columns" };
            win.files.setViewMode(arg === "icons" ? "grid" : arg);
            return { ok: true };
        case "hidden": {
            const want = onOff(arg);
            if (want === undefined)
                return { ok: false, error: "usage: hidden on|off" };
            if (win.folder.showHidden !== want)
                win.show(win.folder.toggleHidden(win.files.currentIndex));
            return { ok: true };
        }
        case "preview": {
            const want = onOff(arg);
            if (want === undefined || picking)
                return { ok: false, error: picking ? "no preview in the file picker" : "usage: preview on|off" };
            if (previewOn !== want)
                togglePreview();
            return { ok: true };
        }
        case "sort": {
            const parts = arg.split("\t");
            const key = sortKeys[parts[0]];
            const dir = parts[1] || "asc";
            if (key === undefined || (dir !== "asc" && dir !== "desc"))
                return { ok: false, error: "usage: sort name|size|modified|kind|created|permissions|owner [asc|desc]" };
            // sortBy reverses the direction if the column is already the sort column, otherwise sorts ascending
            if (win.folder.sortKey !== key || win.folder.sortDesc !== (dir === "desc"))
                win.show(win.folder.sortBy(key, win.files.currentIndex));
            if (win.folder.sortDesc !== (dir === "desc"))
                win.show(win.folder.sortBy(key, win.files.currentIndex));
            win.files.scrollTop();
            return { ok: true };
        }
        }
        return { ok: false, error: "unknown command: " + verb };
    }

    // No menu bar in the window: the menu lives in the fili-bar (fallback appmenu/fili-file.json, commands above)

    // No file shortcuts while typing (rename, path) or under the confirmation
    function showTip(owner, text) { tooltip.show(owner, { text: text }); }
    function hideTip(owner) { tooltip.hide(owner); }
    readonly property bool typing: menu.visible || nameInput.activeFocus || win.files.editing || pathBar.editing || searchInput.hasFocus || confirm.visible || infoCard.visible || matchBox.visible || bulkBox.visible || conflictBox.visible || compressBox.visible || openWithBox.visible || passwordBox.visible || shareBox.visible || connectBox.visible || aboutCard.visible
    function trashSelection() {
        const row = win.folder.trash(win.files.targetsText(), win.files.currentIndex);
        win.files.reloaded();
        win.show(row);
    }
    function newFolder() {
        renameCreated(win.folder.newFolder());
    }
    // An empty file: the name typed, extension included, says what it is
    function newFile() {
        renameCreated(win.folder.newFile());
    }
    function renameCreated(row) {
        if (row >= 0) {
            win.files.select(row);
            win.files.startRename();
        }
    }
    function putBack() {
        win.show(win.folder.putBack(win.files.targetsText(), win.files.currentIndex));
    }
    // Context menu: entries depending on the selection (none: the folder itself)
    function openMenu(p) {
        if (picking)
            return;
        const t = win.files.targets().filter(path => win.files.selected[path]);
        win.folder.refreshPaste();
        const one = t.length === 1;
        const trash = win.folder.inTrash;
        const archives = t.length > 0 && win.folder.allArchives(t.join("\n"));
        const list = [];
        if (t.length > 0) {
            list.push({ id: "open", label: Fili.tr("Open"), enabled: one });
            if (one && !win.folder.pathIsDir(t[0])) {
                // The preferred applications of the type, then "Other…" for any installed one
                const apps = JSON.parse(win.folder.openWithList(t[0]));
                list.push({
                    id: "with", label: Fili.tr("Open With"),
                    children: apps.map(a => ({ id: "app:" + a.id, label: a.name })).concat([{ id: "withother", label: Fili.tr("Other…") }])
                });
                const editors = JSON.parse(win.folder.editWithList(t[0]));
                list.push({ id: "edit", label: Fili.tr("Edit"), enabled: editors.length > 0 });
                list.push({
                    id: "editwith", label: Fili.tr("Edit With"),
                    children: editors.map(a => ({ id: "editor:" + a.id, label: a.name })).concat([{ id: "editother", label: Fili.tr("Other…") }])
                });
            }
            list.push({ id: "quicklook", label: Fili.tr("Quick Look"), hint: "Space", enabled: one });
            list.push({ separator: true });
            list.push({ id: "copy", label: Fili.tr("Copy"), hint: "Ctrl+C" });
            if (!trash)
                list.push({ id: "cut", label: Fili.tr("Cut"), hint: "Ctrl+X" });
        }
        if (!trash)
            list.push({ id: "paste", label: Fili.tr("Paste"), hint: "Ctrl+V", enabled: win.folder.canPaste && win.folder.results === "" });
        if (t.length > 0) {
            list.push({ separator: true });
            list.push({
                id: "copyas", label: Fili.tr("Copy Path As"),
                children: [
                    { id: "copyas:path", label: Fili.tr("Copy Full Path"), hint: "Ctrl+Shift+C" },
                    { id: "copyas:name", label: Fili.tr("Copy Name"), hint: "Ctrl+Alt+C" },
                    { id: "copyas:stem", label: Fili.tr("Copy Name Without Extension") },
                    { id: "copyas:parent", label: Fili.tr("Copy Parent Folder") }
                ]
            });
            if (one && win.folder.pathIsDir(t[0]) && !Fili.isFavorite(t[0])) {
                menuPath = t[0];
                list.push({ id: "addfav", label: Fili.tr("Add to Favorites") });
            }
            if (!trash)
                list.push({ id: "rename", label: one ? Fili.tr("Rename") : Fili.tr("Rename Items…"), hint: "F2" });
            if (!trash)
                list.push({ id: "duplicate", label: Fili.tr("Duplicate"), hint: "Ctrl+D" });
            if (trash)
                list.push({ id: "putback", label: Fili.tr("Put Back") });
            else
                list.push({ id: "trash", label: Fili.tr("Move to Trash"), hint: "Del" });
            if (!trash) {
                list.push({ separator: true });
                if (archives)
                    list.push({ id: "extract", label: Fili.tr("Extract Here") });
                list.push({ id: "compress", label: Fili.tr("Compress…") });
                list.push({ id: "print", label: Fili.tr("Print…"), enabled: t.some(p => !win.folder.pathIsDir(p)) });
                list.push({ id: "share", label: Fili.tr("Share…"), enabled: t.some(p => !win.folder.pathIsDir(p)) });
            }
            list.push({ separator: true });
            list.push({ id: "info", label: Fili.tr("Get Info"), hint: "Ctrl+I" });
        }
        if (!trash && (t.length === 0 || (one && win.folder.pathIsDir(t[0])))) {
            menuPath = t.length === 1 ? t[0] : "";
            list.push({ id: "terminal", label: Fili.tr("Open Terminal Here") });
        }
        // On the folder background: display (list or grid, hidden files, sort)
        if (t.length === 0) {
            list.push({ separator: true });
            list.push({ id: "view:list", label: Fili.tr("View as List"), hint: "Ctrl+1", checked: win.files.viewMode === "list" });
            list.push({ id: "view:grid", label: Fili.tr("View as Icons"), hint: "Ctrl+2", checked: win.files.tiles });
            list.push({ id: "view:columns", label: Fili.tr("View as Columns"), hint: "Ctrl+3", checked: win.files.viewMode === "columns" });
            list.push({ id: "hidden", label: Fili.tr("Show Hidden Files"), hint: "Ctrl+H", checked: win.folder.showHidden });
            list.push({
                id: "sort", label: Fili.tr("Sort By"),
                children: win.files.allColumns.map(c => ({ id: "sort:" + c.sort, label: c.label, checked: win.folder.sortKey === c.sort }))
                    .concat([{ id: "sort:0", label: Fili.tr("Name"), checked: win.folder.sortKey === 0 }]).sort((a, b) => parseInt(a.id.slice(5)) - parseInt(b.id.slice(5)))
            });
        }
        if (!trash) {
            list.push({ separator: true });
            list.push({ id: "newfolder", label: Fili.tr("New Folder"), hint: "Ctrl+Shift+N" });
            list.push({ id: "newfile", label: Fili.tr("New File"), hint: "Ctrl+Alt+N" });
        } else {
            list.push({ separator: true });
            list.push({ id: "empty", label: Fili.tr("Empty Trash") });
        }
        menu.open(p.x, p.y, list);
    }
    // Columns of the list: right click on a header (the name is always there)
    // Search filters offered by a column header (see query.rs for the syntax); the name offers the types
    function columnFilters(column) {
        const types = [
            { id: "filter:type:folder", label: Fili.tr("Only Folders") },
            { id: "filter:type:image", label: Fili.tr("Only Images") },
            { id: "filter:type:video", label: Fili.tr("Only Videos") },
            { id: "filter:type:audio", label: Fili.tr("Only Audio Files") },
            { id: "filter:type:doc", label: Fili.tr("Only Documents") },
            { id: "filter:type:archive", label: Fili.tr("Only Archives") }
        ];
        const sizes = [
            { id: "filter:size:<100k", label: Fili.tr("Smaller than 100 KiB") },
            { id: "filter:size:>1M", label: Fili.tr("Larger than 1 MiB") },
            { id: "filter:size:>100M", label: Fili.tr("Larger than 100 MiB") },
            { id: "filter:size:>1G", label: Fili.tr("Larger than 1 GiB") }
        ];
        const dates = [
            { id: "filter:modified:today", label: Fili.tr("Modified Today") },
            { id: "filter:modified:week", label: Fili.tr("Modified in the Last 7 Days") },
            { id: "filter:modified:month", label: Fili.tr("Modified in the Last 30 Days") },
            { id: "filter:modified:>1y", label: Fili.tr("Not Modified for a Year") }
        ];
        const key = column === "size" ? "size" : column === "modified" ? "modified" : column === "name" || column === "kind" ? "type" : "";
        if (key === "")
            return [];
        const list = key === "size" ? sizes : key === "modified" ? dates : types;
        if (searchInput.text !== win.folder.withFilter(searchInput.text, key + ":"))
            list.push({ id: "filter:" + key + ":", label: Fili.tr("Remove This Filter") });
        list.push({ separator: true });
        return list;
    }
    function openColumnsMenu(p, column) {
        const list = win.columnFilters(column).concat([{ id: "", label: Fili.tr("Name"), checked: true, enabled: false }]);
        win.files.allColumns.forEach(c => list.push({ id: "col:" + c.key, label: c.label, checked: win.files.enabledKeys.indexOf(c.key) >= 0 }));
        menu.open(p.x, p.y, list);
    }
    // Menu of a path (breadcrumb segment or sidebar place)
    property string menuPath: ""
    function openPathMenu(path, x, y, crumb, removable, frequent) {
        menuPath = path;
        const p = menu.mapFromItem(null, x, y);
        menuAt = p;
        const list = [{ id: "gopath", label: Fili.tr("Open") }, { separator: true }];
        if (removable)
            list.push({ id: "remfav", label: Fili.tr("Remove from Favorites") });
        else if (frequent)
            list.push({ id: "remfreq", label: Fili.tr("Remove from Recents") });
        else if (crumb && !Fili.isFavorite(path))
            list.push({ id: "addfav", label: Fili.tr("Add to Favorites") });
        // A favorite takes the icon the user likes
        if (!crumb && Fili.isFavorite(path))
            list.push({ id: "favicon", label: Fili.tr("Change Icon…") });
        list.push({ id: "copypath", label: Fili.tr("Copy Full Path") });
        // The "Trash" place of the sidebar: empty it without entering it
        if (path === Fili.trashPath() && !crumb)
            list.push({ separator: true }, { id: "empty", label: Fili.tr("Empty Trash"), enabled: trashFull });
        menu.open(p.x, p.y, list);
    }
    function menuAction(id) {
        if (id.startsWith("tab:")) {
            const i = tabs.indexOf(menuTab);
            menuTab = null;
            if (i < 0)
                return;
            if (id === "tab:pin")
                pinTab(i, !tabs[i].pinned);
            else if (id === "tab:icon")
                openIconPicker(tabPath(i), menuAt.x, menuAt.y);
            else if (id === "tab:close")
                closeTab(i);
            else if (id === "tab:others")
                closeOtherTabs(i);
            else if (id === "tab:right")
                closeTabsRight(i);
            return;
        }
        const t = win.files.targetsText();
        if (id.startsWith("view:"))
            win.files.setViewMode(id.slice(5));
        else if (id === "hidden")
            win.show(win.folder.toggleHidden(win.files.currentIndex));
        else if (id.startsWith("sort:")) {
            win.show(win.folder.sortBy(parseInt(id.slice(5)), win.files.currentIndex));
            win.files.scrollTop();
        }
        else if (id.startsWith("filter:"))
            searchInput.text = win.folder.withFilter(searchInput.text, id.slice(7));
        else if (id.startsWith("col:")) {
            const key = id.slice(4);
            const on = win.files.enabledKeys.indexOf(key) >= 0;
            win.files.setColumns(win.files.allColumns.map(c => c.key).filter(k => k === key ? !on : win.files.enabledKeys.indexOf(k) >= 0));
        } else if (id.startsWith("filter:")) {
            pickFilterIndex = parseInt(id.slice(7));
            win.folder.setPickFilter(pickFilterIndex - 1);
            win.files.reloaded();
        } else if (id === "gopath")
            win.open(menuPath);
        else if (id === "copypath")
            Fili.copyText(menuPath);
        else if (id.startsWith("copyas:"))
            win.copyAs(id.slice(7));
        else if (id === "addfav")
            Fili.addFavorite(menuPath);
        else if (id === "remfav")
            Fili.removeFavorite(menuPath);
        else if (id === "favicon")
            win.openIconPicker(menuPath, menuAt.x, menuAt.y);
        else if (id === "remfreq")
            Fili.forgetVisit(menuPath);
        else if (id === "open")
            win.show(win.folder.activate(win.files.currentIndex));
        else if (id.startsWith("app:"))
            win.folder.openWith(id.slice(4), win.files.targets()[0]);
        else if (id === "edit") {
            const editors = JSON.parse(win.folder.editWithList(win.files.targets()[0]));
            if (editors.length > 0)
                win.folder.openWith(editors[0].id, win.files.targets()[0]);
        }
        else if (id.startsWith("editor:"))
            win.folder.openWith(id.slice(7), win.files.targets()[0]);
        else if (id === "withother")
            openWithBox.open(win.files.targets()[0], false);
        else if (id === "editother")
            openWithBox.open(win.files.targets()[0], true);
        else if (id === "quicklook")
            win.folder.quicklook(win.files.targets()[0]);
        else if (id === "copy")
            win.folder.copy(t);
        else if (id === "cut")
            win.folder.cut(t);
        else if (id === "paste")
            win.folder.paste();
        else if (id === "rename")
            aRename.trigger();
        else if (id === "duplicate")
            win.folder.duplicate(t);
        else if (id === "info")
            win.showInfo();
        else if (id === "terminal")
            win.folder.terminal(menuPath);
        else if (id === "trash")
            win.trashSelection();
        else if (id === "putback")
            win.putBack();
        else if (id === "extract")
            aExtract.trigger();
        else if (id === "compress")
            aCompress.trigger();
        else if (id === "share")
            aShare.trigger();
        else if (id === "print")
            aPrint.trigger();
        else if (id === "newfolder")
            win.newFolder();
        else if (id === "newfile")
            win.newFile();
        else if (id === "empty")
            win.askEmpty();
        win.files.focusList();
    }
    Shortcut { sequence: "Escape"; enabled: !win.typing && win.folder.busy; onActivated: win.folder.cancel() }
    Shortcut { sequence: "Escape"; enabled: win.picking && !win.typing && !win.folder.busy; onActivated: Fili.pickCancel() }
    Shortcut { sequence: "Escape"; enabled: win.nearby && !win.picking && !win.typing; onActivated: win.nearby = false }
    Shortcut { sequence: "Escape"; enabled: win.usage && !win.picking && !win.typing; onActivated: diskUsage.close() }
    Shortcut { sequence: "Ctrl+A"; enabled: win.picking && !win.typing && Fili.pickMultiple(); onActivated: win.files.selectAll() }

    // Back/forward buttons of the mouse, everywhere in the window
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.BackButton | Qt.ForwardButton
        onClicked: e => win.show(e.button === Qt.BackButton ? win.folder.back() : win.folder.forward())
    }

    Rectangle {
        id: toolbar
        width: parent.width
        height: win.headerShown ? FiliTheme.toolbarHeight : 0
        visible: win.headerShown
        color: FiliTheme.background
        // Folds the sidebar to a rail of icons, or shows it again
        FiliSidebarToggle {
            id: sideToggle
            side: sideState
            anchors { left: parent.left; leftMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
        }
        // Back / forward: two frameless arrow buttons (kit, night ink look)
        FiliNavCapsule {
            id: nav
            x: sideToggle.x + sideToggle.width + FiliTheme.space1
            anchors.verticalCenter: parent.verticalCenter
            backTip: Fili.tr("Back")
            forwardTip: Fili.tr("Forward")
            canBack: win.folder.canBack
            canForward: win.folder.canForward
            onBack: win.show(win.folder.back())
            onForward: win.show(win.folder.forward())
        }
        // Fuzzy search (Ctrl+F) in the folder shown and all its subfolders, best results first, Esc clears
        // Window buttons at the far right: close, and the panel of window actions (niri only)
        Rectangle {
            id: closeButton
            visible: win.windowButtons
            anchors { right: parent.right; rightMargin: (toolbar.height - height) / 2; verticalCenter: parent.verticalCenter }
            width: 28
            height: 24
            radius: FiliTheme.radiusControl
            color: closeArea.pressed ? FiliTheme.danger : closeArea.containsMouse ? FiliTheme.alpha(FiliTheme.danger, 0.75) : "transparent"
            WindowGlyph {
                anchors.centerIn: parent
                kind: "close"
                width: 16
                height: 16
                color: closeArea.containsMouse ? "#ffffff" : FiliTheme.text
            }
            MouseArea {
                id: closeArea
                anchors.fill: parent
                hoverEnabled: true
                onClicked: win.quit()
            }
            Accessible.role: Accessible.Button
            Accessible.name: Fili.tr("Close window")
        }
        FiliWindowButton {
            id: windowButton
            visible: win.windowButtons
            panel: windowPanel
            anchors { right: closeButton.left; rightMargin: FiliTheme.space1; verticalCenter: parent.verticalCenter }
        }
        // Ask Lia about this application (the chat session scoped to it); only where the chat is installed
        FiliLiaButton {
            id: liaButton
            visible: Fili.hasTool("fili-ai-daemon")
            anchors { right: windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: windowButton.visible || closeButton.visible ? FiliTheme.space1 : (toolbar.height - height) / 2; verticalCenter: parent.verticalCenter }
        }
        // The search field of the kit: magnifier, no frame until focused, tinted while a filter applies, × and Esc clear it
        FiliTextField {
            id: searchInput
            anchors { right: liaButton.visible ? liaButton.left : windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: liaButton.visible || windowButton.visible || closeButton.visible ? FiliTheme.space3 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
            width: Math.max(160, Math.min(240, toolbar.width * 0.2))
            search: true
            active: win.folder.filter !== ""
            // Says that filters exist (the column headers offer them too)
            placeholder: Fili.tr("Search, type:pdf…")
            onTextChanged: if (text !== win.folder.filter) win.folder.setFilter(text)
            // Enter and Esc hand the keys back to the list; ↓ (the field gives up its focus) too
            onAccepted: win.files.focusList()
            onCleared: win.files.focusList()
            onHasFocusChanged: {
                if (hasFocus)
                    return;
                if (text === "")
                    win.searchOpen = false;
                Qt.callLater(() => {
                    if (!win.activeFocusItem || win.activeFocusItem === win.contentItem)
                        win.files.focusList();
                });
            }
            Connections {
                target: win.folder
                function onChanged() {
                    if (win.folder.filter === "" && searchInput.text !== "")
                        searchInput.text = "";
                }
            }
        }
        PreviewButton {
            id: previewButton
            visible: !win.picking
            anchors { right: searchInput.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
            on: win.previewOn
            onClicked: win.togglePreview()
        }
        FiliViewSwitch {
            id: viewSwitch
            anchors { right: win.picking ? searchInput.left : previewButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            // A narrow header shows the current mode only, with a ▾ for the other
            compact: toolbar.width < 720
            mode: win.files.viewMode
            // The kit's two drawn pictograms are list and grid: the three modes use its line icons
            modes: [{ key: "list", icon: "list", tip: Fili.tr("View as List") }, { key: "grid", icon: "grid", tip: Fili.tr("View as Icons") }, { key: "columns", icon: "columns", tip: Fili.tr("View as Columns") }]
            onChose: m => win.files.setViewMode(m)
        }
        Row {
            id: trashTools
            anchors { right: viewSwitch.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            spacing: 2
            visible: win.folder.inTrash
            FiliButton {
                label: Fili.tr("Put back")
                onClicked: win.putBack()
            }
            FiliButton {
                label: Fili.tr("Empty Trash")
                onClicked: win.askEmpty()
            }
        }
        // Title: name of the folder shown (the full path is in the status bar)
        Text {
            anchors { left: nav.right; leftMargin: FiliTheme.space5; right: trashTools.visible ? trashTools.left : viewSwitch.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            text: win.title
            elide: Text.ElideMiddle
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            font.weight: FiliTheme.weightAccent
            color: FiliTheme.text
        }
    }
    Rectangle {
        id: toolbarLine
        anchors.top: toolbar.bottom
        width: parent.width
        height: win.headerShown ? 1 : 0
        visible: win.headerShown
        color: FiliTheme.divider
    }

    Sidebar {
        id: sidebar
        anchors { top: toolbarLine.bottom; bottom: debug.top; left: parent.left }
        folded: sideState.folded
        current: win.nearby && !win.picking ? "nearby:" : win.usage && !win.picking ? "usage:" : win.networkView ? "network:" : win.folder.shown
        onOpen: p => win.open(p)
        onOpenInTab: p => win.openInTab(p)
        onConnectTo: address => connectBox.open(address)
        onOpenServer: (uri, name) => Fili.listShares(uri, name)
        onDropped: (urls, dest, copy) => win.folder.dropItems(urls, dest, copy)
        onContext: (path, removable, frequent, x, y) => win.openPathMenu(path, x, y, false, removable, frequent)
    }
    Rectangle {
        id: sideLine
        anchors { top: toolbarLine.bottom; bottom: debug.top; left: sidebar.right }
        width: 1
        color: FiliTheme.divider
    }

    // Tabs (from two): the fili-ui tab row, the same in every application: move (drag, Ctrl+Shift+Left / Right), close (× on hover,
    // middle click, Delete), detach (drag far from the bar). Files dropped on a tab go into its folder
    function tabPath(i) { return win.tabs[i] && win.tabs[i].active ? win.tabs[i].active.folder.shown : ""; }
    function tabLabel(i) {
        const p = tabPath(i);
        return p === "/" ? "/" : p === Fili.home() ? Fili.home().split("/").pop() : p.split("/").pop();
    }
    FiliTabBar {
        id: tabBar
        anchors { top: toolbarLine.bottom; left: sideLine.right; right: previewLine.left }
        height: visible ? FiliTheme.tabBarHeight : 0
        visible: win.tabs.length > 1 && !win.picking
        // A pinned tab is only the icon of its folder (the one chosen for it, or its own), its name in the tooltip
        model: win.tabs.map((t, i) => t.pinned ? { label: win.tabLabel(i), icon: win.names >= 0 ? Fili.folderIcon(win.tabPath(i)) : "", closable: false, compact: true } : { label: win.tabLabel(i), closable: true })
        currentIndex: win.tabIndex
        onTabClicked: i => win.switchTab(i)
        onCloseRequested: i => win.closeTab(i)
        onDetachRequested: i => win.detachTab(i)
        onContextRequested: (i, x, y) => win.openTabMenu(i, x, y)
        onReordered: (from, to) => win.moveTab(from, to)
        // A tab let go over the panes of the tab shown joins it (its panes beside the one under the pointer)
        dropInto: (index, x, y) => win.tabDropInto(index, x, y)
        onTabDragMoved: (index, x, y) => win.dropAt = win.tabDropAt(index, x, y)
        onTabDragEnded: win.dropAt = null
        onTabDropped: (i, d) => {
            win.folder.dropItems(d.urls.map(u => u.toString()).join("\n"), win.tabPath(i), DropMode.isCopy(d));
            d.acceptProposedAction();
        }
    }
    // Results shown in place of the folder (search from the assistant)
    Rectangle {
        id: resultsBar
        anchors { top: tabBar.bottom; left: sideLine.right; right: parent.right }
        height: win.folder.results !== "" ? 28 : 0
        visible: win.folder.results !== ""
        color: FiliTheme.surface
        Text {
            anchors { left: parent.left; leftMargin: FiliTheme.margin; right: closeResults.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            elide: Text.ElideRight
            text: win.networkView ? (win.files.active.count === 0 ? Fili.tr("No server connected. Connect to Server… (Ctrl+K) adds one.") : Fili.tr("Connected servers and shares")) : Fili.tr("Results") + ": " + win.folder.results
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeList
            color: FiliTheme.text
        }
        FiliButton {
            id: closeResults
            anchors { right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            label: Fili.tr("Close results")
            onClicked: {
                win.folder.closeResults();
                win.files.focusList();
            }
        }
    }
    Connections {
        target: win.folder
        function onChanged() {
            if (win.nearby && win.folder.shown !== win.nearbyFrom)
                win.nearby = false;
            if (win.usage && win.folder.shown !== win.usageFrom)
                win.usage = false;
        }
    }
    NearbyView {
        id: nearbyView
        anchors { top: toolbarLine.bottom; bottom: debug.top; left: sideLine.right; right: parent.right }
        visible: win.nearby && !win.picking
        z: 5
        onNotice: text => {
            win.notice = text;
            noticeTimer.restart();
        }
        onOpenPath: p => win.open(p)
    }
    UsageView {
        id: diskUsage
        anchors { top: toolbarLine.bottom; bottom: debug.top; left: sideLine.right; right: parent.right }
        visible: win.usage && !win.picking
        z: 5
        // Its Trash goes through the folder's (Undo brings the items back); Show in Casier goes to the item
        trashPaths: paths => {
            win.folder.trash(paths.join("\n"), win.files.currentIndex);
            win.files.reloaded();
            return paths.filter(p => !Fili.pathExists(p));
        }
        reveal: p => win.reveal(p)
        onClosed: {
            win.usage = false;
            win.files.focusList();
        }
    }
    // Panes: each tab is a FiliSplitView whose leaves are folder panes (paneComponent), split right or down (View >
    // Split Right / Split Down, the tools at the top right of a pane), moved with the grip of those tools (another place
    // of the tab, another tab, a new tab, a window of its own). The toolbar, the path, the status bar and every command
    // act on the active pane (the one with the keyboard)
    Item {
        id: paneStack
        anchors { top: resultsBar.bottom; bottom: debug.top; left: sideLine.right; right: previewLine.left }
        // Before the first tab: an empty list, never shown, so that win.files always has a value
        FileList {
            id: idleFiles
            visible: false
            folder: idleFolder
        }
    }
    Component {
        id: tabComponent
        FiliSplitView {
            id: split
            anchors.fill: parent
            visible: false
            shown: false
            // The active pane says so with its caption (paneComponent); the others keep their colours
            dimmed: 1
            onAdopted: v => v.paneTab = split
            // Pinned (pinTab): the folder it was pinned on, followed in the shared list when its pane goes elsewhere
            property bool pinned: false
            property string pinnedAt: ""
            readonly property string where: active ? active.folder.shown : ""
            onWhereChanged: {
                if (pinned && where !== "" && where !== pinnedAt) {
                    win.storePin(pinnedAt, where);
                    pinnedAt = where;
                }
            }
            onUserFocused: v => win.paneFocused(v)
        }
    }
    // One folder pane: its own folder (FolderModel: place, history, search, operations) and view (FileList: list, icons or
    // columns, selection). With several panes in the tab, a caption at its top names its folder (accented on the active one)
    Component {
        id: paneComponent
        FocusScope {
            id: fp
            property var paneTab: null
            property real inset: 0
            readonly property FolderModel folder: paneModel
            readonly property FileList files: paneFiles
            // The pane the window's commands act on
            readonly property bool current: paneTab !== null && paneTab === win.tab && paneTab.active === fp
            readonly property bool several: paneTab !== null && paneTab.leaves.length > 1
            // Column view: the parents and the selected folder read their folder again when this changes
            property int columnsRev: 0
            // Three columns at least (parent, folder shown, selected folder): narrower ones when the pane is
            readonly property int columnWidth: Math.max(120, Math.min(240, Math.floor(fp.width / 3)))
            // The window's commands go to this pane from now on (a click, a drop, a menu on it)
            function activate() {
                if (paneTab && paneTab.active !== fp)
                    paneTab.setActive(fp);
            }
            function showRow(row) {
                if (row >= 0)
                    paneFiles.select(row);
            }
            // The keyboard given to the pane goes to its list; any focus inside makes it the active pane
            onActiveFocusChanged: {
                if (!activeFocus)
                    return;
                activate();
                if (win.activeFocusItem === fp)
                    paneFiles.focusList();
            }

            FolderModel { id: paneModel }
            Connections {
                target: paneModel
                function onChanged() {
                    win.paneTouched(fp);
                }
                function onReloaded() {
                    win.checkTrash();
                    fp.columnsRev++;
                    paneFiles.reloaded();
                }
                function onColumnsChanged() { fp.columnsRev++; }
                function onConflict(names, dest) { win.askConflict(paneModel, names, dest); }
                function onPasswordNeeded(list, bad) { passwordBox.open(list, bad, paneModel); }
                // A share of a server was opened in the list: connect it (the password kept in the keyring is used)
                function onConnectRequested(uri) { Fili.connectServer(uri, "", "", false); }
            }
            // The folders of the other columns are watched too (empty outside the column view)
            readonly property string columnFolders: paneStrip.parents.concat(paneChild.target).join("\n")
            onColumnFoldersChanged: paneModel.watchColumns(columnFolders)

            // A click anywhere in the pane makes it the active one (a passive grab: the click goes on to what is under it)
            Item {
                anchors.fill: parent
                z: 50
                PointHandler {
                    acceptedButtons: Qt.AllButtons
                    onActiveChanged: if (active) fp.activate()
                }
            }
            Rectangle {
                id: paneCaption
                visible: fp.several
                anchors { top: parent.top; left: parent.left; right: parent.right }
                height: visible ? 28 : 0
                color: FiliTheme.backgroundDeep
                Rectangle {
                    anchors { left: parent.left; right: parent.right; top: parent.top }
                    height: 2
                    color: fp.current ? FiliTheme.accentColor : "transparent"
                }
                Text {
                    anchors { left: parent.left; leftMargin: FiliTheme.space3; right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                    elide: Text.ElideMiddle
                    text: paneModel.shown === "/" ? "/" : (win.names >= 0 ? Fili.nameOf(paneModel.shown) : "")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    font.weight: fp.current ? Font.DemiBold : Font.Normal
                    color: fp.current ? FiliTheme.text : FiliTheme.textSecondary
                }
                Rectangle {
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                    height: 1
                    color: FiliTheme.divider
                }
            }
            // Column view: the bar that scrolls all the columns sideways
            FiliHScrollBar {
                id: paneColumnsBar
                visible: paneFiles.columns && span > 1
                anchors { bottom: parent.bottom; left: parent.left; right: parent.right }
                flick: paneStrip.flick
                step: fp.columnWidth
            }
            // Column view: [parents of the folder shown][the folder shown, the FileList][the selected folder], scrolling together
            Item {
                id: paneArea
                clip: true
                anchors { top: paneCaption.bottom; bottom: paneColumnsBar.visible ? paneColumnsBar.top : parent.bottom; left: parent.left; right: parent.right }
                ColumnsStrip {
                    id: paneStrip
                    visible: paneFiles.columns
                    anchors.fill: parent
                    paneWidth: fp.columnWidth
                    // Nothing is listed outside the column view
                    path: paneFiles.columns ? paneModel.path : ""
                    showHidden: paneModel.showHidden
                    sortKey: paneModel.sortKey
                    sortDesc: paneModel.sortDesc
                    rev: fp.columnsRev
                    onPicked: (p, d) => {
                        fp.activate();
                        fp.showRow(paneModel.go(p));
                        if (!d)
                            paneFiles.chosen(p);
                    }
                }
                Rectangle {
                    id: paneChild
                    // The content of the selected folder, to browse before going in
                    readonly property string target: {
                        const keys = Object.keys(paneFiles.selected);
                        const p = keys.length === 1 ? keys[0] : keys.length === 0 && paneFiles.currentIndex >= 0 ? paneModel.pathAt(paneFiles.currentIndex) : "";
                        return paneFiles.columns && p !== "" && paneModel.pathIsDir(p) ? p : "";
                    }
                    // A single selected file: its preview takes the place of the content
                    readonly property string file: {
                        const keys = Object.keys(paneFiles.selected);
                        const p = keys.length === 1 ? keys[0] : keys.length === 0 && paneFiles.currentIndex >= 0 ? paneModel.pathAt(paneFiles.currentIndex) : "";
                        return p !== "" && !paneModel.pathIsDir(p) ? p : "";
                    }
                    visible: paneFiles.columns && (target !== "" || file !== "")
                    x: paneFiles.x + paneFiles.width
                    width: Math.max(fp.columnWidth, paneArea.width - x)
                    anchors { top: parent.top; bottom: parent.bottom }
                    color: FiliTheme.background
                    Preview {
                        visible: paneChild.file !== "" && !(preview.visible && fp.current)
                        anchors { top: parent.top; bottom: parent.bottom; left: parent.left }
                        width: Math.min(parent.width, 320)
                        path: paneChild.visible && visible ? paneChild.file : ""
                    }
                    ColumnPane {
                        anchors { top: parent.top; bottom: parent.bottom; left: parent.left }
                        width: fp.columnWidth
                        folderPath: paneChild.target
                        showHidden: paneModel.showHidden
                        sortKey: paneModel.sortKey
                        sortDesc: paneModel.sortDesc
                        rev: fp.columnsRev
                        onPicked: (p, d) => {
                            fp.activate();
                            fp.showRow(paneModel.go(p));
                            // A file clicked in the column: chosen by the user (fills the name of the save picker)
                            if (!d)
                                paneFiles.chosen(p);
                        }
                    }
                }
                FileList {
                    id: paneFiles
                    // Column view: one column wide, after the parents (it scrolls with them)
                    x: paneFiles.columns ? paneStrip.parents.length * fp.columnWidth - paneStrip.flick.contentX : 0
                    width: paneFiles.columns ? fp.columnWidth : paneArea.width
                    anchors { top: parent.top; bottom: parent.bottom }
                    folder: paneModel
                    // The selection of the other panes stays, in the colour of an inactive window
                    windowActive: win.active && fp.current
                    onOpenRow: row => {
                        fp.activate();
                        win.openRow(row);
                    }
                    onOpenInTab: p => win.openInTab(p)
                    onGoUp: {
                        fp.activate();
                        fp.showRow(paneModel.up());
                    }
                    onDropped: (urls, dest, copy) => paneModel.dropItems(urls, dest, copy)
                    onContext: (x, y) => {
                        fp.activate();
                        win.openMenu(paneFiles.mapToItem(menu, x, y));
                    }
                    onHeaderContext: (x, y, key) => {
                        fp.activate();
                        win.openColumnsMenu(paneFiles.mapToItem(menu, x, y), key);
                    }
                }
            }
            // The pointer anywhere over the pane (caption, columns, list) shows its tools: on its way up to them it crosses
            // the caption, which is not the list
            HoverHandler {
                id: paneHover
            }
            // Split Right, Split Down and the grip that moves the pane, at its top right while the pointer is over it
            FiliPaneTools {
                id: paneTools
                visible: !win.picking && (dragging || (paneHover.hovered || hovered) && win.paneDrag === null)
                movable: fp.several || win.tabs.length > 1
                anchors { top: parent.top; right: parent.right; topMargin: fp.several ? 0 : FiliTheme.space1; rightMargin: FiliTheme.space3 }
                z: 60
                onSplitRequested: dir => win.splitPane(fp, dir)
                onDragMoved: (x, y) => win.paneDragMoved(fp, x, y)
                onDragEnded: win.paneDragEnded(fp)
                onDragCanceled: win.paneDragCanceled()
            }
        }
    }
    // Moving a pane with the mouse: where it would go (half of the pane under the pointer, or all of it for an exchange),
    // a band for a new tab when the row is hidden, and the folder of the dragged pane under the pointer
    FiliPaneDrop {
        id: paneDrop
        anchors.fill: paneStack
        z: 45
        view: win.tab
        dragging: win.paneDrag !== null
        target: win.dropAt
        // The label is drawn in the content of the window
        point: win.contentItem.mapFromItem(null, win.dragPoint.x, win.dragPoint.y)
        band: !tabBar.visible && win.tab !== null && win.tab.leaves.length > 1
        bandText: Fili.tr("New Tab")
        label: !win.paneDrag ? "" : win.dropAt && win.dropAt.kind === "window" ? Fili.tr("New Window")
            : win.paneDrag.folder.shown === "/" ? "/" : Fili.nameOf(win.paneDrag.folder.shown)
    }
    // Dividers of the tab shown: a line, and a wider band around it that takes the drag (double click: even again)
    FiliSplitDividers {
        anchors.fill: paneStack
        z: 40
        view: win.tab
    }
    Rectangle {
        id: previewLine
        anchors { top: toolbarLine.bottom; bottom: debug.top; right: preview.left }
        width: preview.visible ? 1 : 0
        color: FiliTheme.divider
    }
    Preview {
        id: preview
        // Chosen width (300 by default); the list keeps at least 320 (below 160 the panel disappears)
        readonly property real room: win.width - FiliTheme.sidebarWidth - 1 - 320
        visible: win.previewOn && !win.picking && room >= 160
        anchors { top: toolbarLine.bottom; bottom: debug.top; right: parent.right }
        width: visible ? Math.min(win.previewWidth, room) : 0
        path: {
            const keys = Object.keys(win.files.selected);
            return keys.length === 1 ? keys[0] : keys.length === 0 && win.files.currentIndex >= 0 ? win.folder.pathAt(win.files.currentIndex) : "";
        }
    }
    // Left edge of the preview panel: dragging it widens (to the left) or narrows it
    MouseArea {
        id: previewGrip
        visible: preview.visible
        property real startX: 0
        property real startWidth: 0
        anchors { top: toolbarLine.bottom; bottom: debug.top; right: preview.left; rightMargin: -4 }
        width: 9
        cursorShape: Qt.SplitHCursor
        onPressed: e => {
            startX = mapToItem(null, e.x, 0).x;
            startWidth = preview.width;
        }
        onPositionChanged: e => {
            if (pressed)
                win.setPreviewWidth(startWidth - (mapToItem(null, e.x, 0).x - startX), false);
        }
        onReleased: Fili.setUiState("preview", String(Math.round(win.previewWidth)))
        onDoubleClicked: win.setPreviewWidth(0)
    }
    FiliMenu {
        id: menu
        onActivated: id => win.menuAction(id)
    }
    // The label under a button or a rail entry (the kit calls win.showTip / hideTip)
    FiliTooltip { id: tooltip }
    FiliIconPicker {
        id: iconPicker
        // "" (Default Icon): back to the folder's own icon
        onPicked: name => Fili.setFolderIcon(target, name)
        onClosed: win.files.focusList()
    }
    FiliWindowPanel {
        id: windowPanel
        anchorRight: width - (toolbar.height - closeButton.height) / 2
        anchorTop: toolbar.height + 1
    }

    // Picker mode: name (save), filter, Cancel and confirmation
    Rectangle {
        id: pickbar
        anchors.bottom: statusbar.top
        width: parent.width
        height: win.picking ? 48 : 0
        visible: win.picking
        color: FiliTheme.background
        Rectangle {
            width: parent.width
            height: 1
            color: FiliTheme.divider
        }
        Rectangle {
            visible: win.pickKind === "save"
            anchors { left: parent.left; leftMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
            width: 300
            height: 26
            radius: FiliTheme.radiusControl
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: nameInput.activeFocus ? FiliTheme.accentColor : FiliTheme.border
            TextInput {
                id: nameInput
                anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2 }
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.text
                selectionColor: FiliTheme.surfaceActive
                selectedTextColor: FiliTheme.text
                onAccepted: win.pickAccept()
                Keys.onEscapePressed: Fili.pickCancel()
            }
        }
        FiliButton {
            visible: win.pickFilters.length > 1
            anchors { left: parent.left; leftMargin: win.pickKind === "save" ? 300 + FiliTheme.margin : FiliTheme.margin - FiliTheme.space3; verticalCenter: parent.verticalCenter }
            height: 26
            label: (win.pickFilters[win.pickFilterIndex] || "") + "  ▾"
            onClicked: menu.open(x + FiliTheme.space2, pickbar.y - win.pickFilters.length * menu.itemHeight - FiliTheme.space4, win.pickFilters.map((n, i) => ({ id: "filter:" + i, label: n })))
        }
        Row {
            anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
            spacing: FiliTheme.space2
            FiliButton {
                height: 26
                label: Fili.tr("Cancel")
                onClicked: Fili.pickCancel()
            }
            FiliButton {
                height: 26
                primary: true
                opacity: win.picked.length > 0 ? 1 : 0.4
                label: Fili.pickAccept() || (win.pickKind === "save" ? Fili.tr("Save") : Fili.pickDirectory() ? Fili.tr("Choose") : Fili.tr("Open"))
                onClicked: win.pickAccept()
            }
        }
    }

    // Debug panel (View > Debug Logs): the log of the window above the status bar, or at the bottom when it is hidden
    FiliDebugPanel {
        id: debug
        anchors { bottom: pickbar.top; left: parent.left; right: parent.right }
    }

    // Status bar: number of items and free space, or the error of the last action
    Rectangle {
        id: statusbar
        // Above the list while a path is typed: its suggestions overflow upwards
        z: pathBar.editing || tasksList.visible ? 150 : 0
        anchors.bottom: parent.bottom
        width: parent.width
        height: win.footerShown ? FiliTheme.statusHeight : 0
        visible: win.footerShown
        // Recessed like Facteur's footer (app-window.md of the filigrane-ui skill)
        color: FiliTheme.backgroundDeep
        Rectangle {
            width: parent.width
            height: FiliTheme.borderWidth
            color: FiliTheme.divider
        }
        // Breadcrumb on the left (click: go there, right click: menu), selection info on the right; an error,
        // a message or an operation in progress take the whole bar
        readonly property bool message: win.folder.busy || win.folder.error !== "" || win.notice !== ""
        PathBar {
            id: pathBar
            anchors { left: parent.left; leftMargin: FiliTheme.margin - FiliTheme.space2; top: parent.top; topMargin: 1; bottom: parent.bottom }
            width: parent.width * 0.6
            visible: (!statusbar.message && win.searchLabel === "") || editing
            fontSize: FiliTheme.sizeSmall
            path: win.folder.shown
            onOpen: p => win.open(p)
            onContext: (p, x, y) => win.openPathMenu(p, x, y, true)
            onDone: {
                editing = false;
                win.files.focusList();
            }
        }
        Text {
            anchors { left: parent.left; leftMargin: FiliTheme.margin; right: parent.horizontalCenter; top: parent.top; topMargin: 1; bottom: parent.bottom }
            visible: !statusbar.message && win.searchLabel !== "" && !pathBar.editing
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
            text: win.searchLabel
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            font.bold: true
            color: FiliTheme.text
        }
        Text {
            anchors { left: pathBar.right; leftMargin: FiliTheme.space3; right: parent.right; rightMargin: FiliTheme.margin; top: parent.top; topMargin: 1; bottom: parent.bottom }
            visible: !statusbar.message && !pathBar.editing
            verticalAlignment: Text.AlignVCenter
            horizontalAlignment: Text.AlignRight
            elide: Text.ElideMiddle
            text: win.searchLabel !== "" ? win.folder.status : win.files.info || win.folder.status
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: FiliTheme.textSecondary
        }
        Text {
            anchors { fill: parent; leftMargin: FiliTheme.space3; rightMargin: FiliTheme.space3 }
            visible: statusbar.message && !win.folder.busy
            verticalAlignment: Text.AlignVCenter
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideMiddle
            text: win.folder.error || win.notice
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: FiliTheme.danger
        }
        // Operation in progress: name, progress, cancel
        Row {
            anchors.centerIn: parent
            visible: win.folder.busy
            spacing: FiliTheme.space3
            // Name of the operation in progress, with the number of those waiting; a click opens the task list
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: win.folder.job + (win.tasks.length > 1 ? "  +" + (win.tasks.length - 1) : "")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: taskHit.containsMouse ? FiliTheme.text : FiliTheme.textSecondary
                MouseArea {
                    id: taskHit
                    anchors { fill: parent; margins: -4 }
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: tasksList.shown = !tasksList.shown
                }
            }
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: 140
                height: 4
                radius: 2
                color: FiliTheme.surfaceHover
                Rectangle {
                    width: parent.width * Math.max(0.05, win.folder.progress)
                    height: parent.height
                    radius: 2
                    color: FiliTheme.accentColor
                }
            }
            FiliButton {
                label: Fili.tr("Cancel")
                onClicked: win.folder.cancel()
            }
        }
        // Task list: the task in progress (progress), then the queue; × removes or stops
        Rectangle {
            id: tasksList
            property bool shown: false
            visible: shown && win.tasks.length > 0
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.top; bottomMargin: FiliTheme.space2 }
            width: 360
            height: win.tasks.length * 30 + 2 * FiliTheme.space1
            radius: FiliTheme.radiusControl
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Column {
                anchors { fill: parent; margins: FiliTheme.space1 }
                Repeater {
                    model: win.tasks
                    Item {
                        required property var modelData
                        required property int index
                        width: parent.width
                        height: 30
                        Text {
                            anchors { left: parent.left; leftMargin: FiliTheme.space2; right: bar.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                            text: modelData.label
                            elide: Text.ElideRight
                            font.family: FiliTheme.font
                            font.pixelSize: FiliTheme.sizeList
                            color: modelData.progress === -2 ? FiliTheme.muted : FiliTheme.text
                        }
                        Rectangle {
                            id: bar
                            visible: modelData.progress !== -2
                            anchors { right: cancelTask.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                            width: 70
                            height: 4
                            radius: 2
                            color: FiliTheme.surfaceHover
                            Rectangle {
                                width: parent.width * Math.max(0.05, modelData.progress)
                                height: parent.height
                                radius: 2
                                color: FiliTheme.accentColor
                            }
                        }
                        Text {
                            id: cancelTask
                            anchors { right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                            text: "×"
                            font.pixelSize: 18
                            color: xArea.containsMouse ? FiliTheme.danger : FiliTheme.muted
                            MouseArea {
                                id: xArea
                                anchors { fill: parent; margins: -6 }
                                hoverEnabled: true
                                onClicked: win.folder.cancelTask(index)
                            }
                        }
                    }
                }
            }
        }
    }

    // Tasks in progress and waiting (copies, moves, archives): refreshed at every change of the operation
    property var tasks: []
    Connections {
        target: win.folder
        function onChanged() { win.tasks = JSON.parse(win.folder.tasks()); }
    }
    // Confirmation (empty the trash, replace a file): Enter validates, Esc cancels
    // "Select by pattern…": *.pdf, photo*, a?.txt (without wildcard: the name contains the text)
    Rectangle {
        id: matchBox
        function open() {
            patternInput.text = "";
            visible = true;
        }
        function apply() {
            visible = false;
            if (patternInput.text.trim() !== "")
                win.files.selectPaths(win.folder.matching(patternInput.text).split("\n"));
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        onVisibleChanged: if (visible) patternInput.forceActiveFocus(); else win.files.focusList()
        MouseArea {
            anchors.fill: parent
            onClicked: matchBox.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 340
            height: matchCard.implicitHeight + 2 * FiliTheme.space4
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Column {
                id: matchCard
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    text: Fili.tr("Select items matching")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Rectangle {
                    width: parent.width
                    height: 26
                    radius: FiliTheme.radiusControl
                    color: FiliTheme.background
                    border.width: FiliTheme.borderWidth
                    border.color: FiliTheme.accentColor
                    TextInput {
                        id: patternInput
                        anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2 }
                        verticalAlignment: TextInput.AlignVCenter
                        clip: true
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.text
                        onAccepted: matchBox.apply()
                        Keys.onEscapePressed: matchBox.visible = false
                    }
                }
                Text {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: Fili.tr("* stands for any text, ? for one character: *.pdf, photo*, a?.txt")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
            }
        }
    }
    // "Share…": sends the selected files to Facteur (a new message with them attached), to a conversation of Conversations,
    // to a paired Bluetooth device or to a LocalSend peer of the local network: the Share sheet of the kit over fili-share,
    // which notifies when the sending is done.
    FiliShareSheet {
        id: shareBox
        onVisibleChanged: if (!visible) win.files.focusList()
        onSent: name => {
            win.notice = Fili.tr("Sending to %1…").replace("%1", name);
            noticeTimer.restart();
        }
    }
    // "Connect to Server…" (Ctrl+K): network drive through gvfs (smb://, sftp://, davs://, ftp://, nfs://); the mounted folder opens
    // on the answer (Fili.mounted), an error is shown in the transient message (Fili.volumeError)
    Rectangle {
        id: connectBox
        property bool busy: false
        // Keep the password in the keyring (needs secret-tool): the next connection of this server asks for nothing
        property bool remember: Fili.hasTool("secret-tool")
        function open(address) {
            busy = false;
            remember = Fili.hasTool("secret-tool");
            serverField.text = address || "";
            userField.text = "";
            passField.text = "";
            visible = true;
        }
        function apply() {
            if (busy || serverField.text.trim() === "")
                return;
            busy = true;
            Fili.connectServer(serverField.text, userField.text, passField.text, remember);
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        onVisibleChanged: if (visible) (serverField.text !== "" ? userField : serverField).field.forceActiveFocus(); else win.files.focusList()
        Connections {
            target: Fili
            function onMounted() { connectBox.busy = false; connectBox.visible = false; }
            function onVolumeError() { connectBox.busy = false; }
        }
        MouseArea {
            anchors.fill: parent
            onClicked: connectBox.visible = false
        }
        component ConnectField: Rectangle {
            property alias text: input.text
            property alias field: input
            property string label
            property bool secret: false
            property bool revealed: false
            property Item next
            width: parent ? parent.width : 100
            height: 26
            radius: FiliTheme.radiusControl
            color: FiliTheme.background
            border.width: FiliTheme.borderWidth
            border.color: input.activeFocus ? FiliTheme.accentColor : FiliTheme.border
            Text {
                visible: input.text === ""
                anchors { left: parent.left; leftMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                text: parent.label
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.muted
            }
            TextInput {
                id: input
                anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: parent.secret ? revealLabel.width + FiliTheme.space3 : FiliTheme.space2 }
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                echoMode: parent.secret && !parent.revealed ? TextInput.Password : TextInput.Normal
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.text
                selectByMouse: true
                onAccepted: connectBox.apply()
                KeyNavigation.tab: parent.next ? parent.next.field : null
                Keys.onEscapePressed: connectBox.visible = false
            }
            // Show / hide the password being typed
            Text {
                id: revealLabel
                visible: parent.secret
                anchors { right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                text: parent.revealed ? Fili.tr("Hide") : Fili.tr("Show")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: revealArea.containsMouse ? FiliTheme.text : FiliTheme.muted
                MouseArea {
                    id: revealArea
                    anchors { fill: parent; margins: -4 }
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: { parent.parent.revealed = !parent.parent.revealed; input.forceActiveFocus(); }
                }
            }
        }
        Rectangle {
            anchors.centerIn: parent
            width: 380
            height: connectCard.implicitHeight + 2 * FiliTheme.space4
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Column {
                id: connectCard
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    text: Fili.tr("Connect to Server")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                ConnectField { id: serverField; label: Fili.tr("smb://server/share"); next: userField }
                ConnectField { id: userField; label: Fili.tr("User (optional)"); next: passField }
                ConnectField { id: passField; label: Fili.tr("Password (optional)"); secret: true; next: serverField }
                Item {
                    visible: Fili.hasTool("secret-tool")
                    width: parent.width
                    height: 20
                    Rectangle {
                        id: rememberBox
                        width: 14
                        height: 14
                        anchors.verticalCenter: parent.verticalCenter
                        radius: 3
                        color: FiliTheme.background
                        border.width: FiliTheme.borderWidth
                        border.color: connectBox.remember ? FiliTheme.accentColor : FiliTheme.border
                        Text {
                            anchors.centerIn: parent
                            visible: connectBox.remember
                            text: "✓"
                            font.family: FiliTheme.font
                            font.pixelSize: FiliTheme.sizeList
                            color: FiliTheme.accentColor
                        }
                    }
                    Text {
                        anchors { left: rememberBox.right; leftMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                        text: Fili.tr("Remember password")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeList
                        color: FiliTheme.text
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: connectBox.remember = !connectBox.remember
                    }
                }
                Text {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: connectBox.busy ? Fili.tr("Connecting…") : Fili.tr("smb://, sftp://, davs://, ftp://, nfs://. The connection stays in the sidebar until you eject it.")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
                Row {
                    spacing: FiliTheme.space2
                    anchors.right: parent.right
                    FiliButton { label: Fili.tr("Cancel"); onClicked: connectBox.visible = false }
                    FiliButton { label: Fili.tr("Connect"); primary: true; onClicked: connectBox.apply() }
                }
            }
        }
    }
    // Bulk rename (F2 with several items): replace text, number, change case; before/after preview
    component BulkField: Rectangle {
        property alias text: input.text
        property string label
        signal edited()
        width: parent ? parent.width : 100
        height: 26
        radius: FiliTheme.radiusControl
        color: FiliTheme.background
        border.width: FiliTheme.borderWidth
        border.color: input.activeFocus ? FiliTheme.accentColor : FiliTheme.border
        Text {
            visible: input.text === ""
            anchors { left: parent.left; leftMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
            text: parent.label
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.muted
        }
        TextInput {
            id: input
            anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2 }
            verticalAlignment: TextInput.AlignVCenter
            clip: true
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.text
            selectByMouse: true
            onTextEdited: parent.edited()
            Keys.onEscapePressed: bulkBox.visible = false
            Keys.onReturnPressed: bulkBox.apply()
            Keys.onEnterPressed: bulkBox.apply()
        }
    }
    Rectangle {
        id: bulkBox
        property string paths: ""
        property string mode: "replace"
        property string caseMode: "lower"
        property var plan: []
        readonly property bool changed: plan.some(r => !r.same)
        readonly property bool valid: plan.length > 0 && plan.every(r => r.ok)
        function open() {
            paths = Object.keys(win.files.selected).join("\n");
            findField.text = "";
            replaceField.text = "";
            patternField.text = "{name} {n}";
            padField.text = "2";
            startField.text = "1";
            mode = "replace";
            caseMode = "lower";
            refresh();
            visible = true;
            findField.forceFocus();
        }
        function refresh() {
            const a = mode === "replace" ? findField.text : mode === "number" ? patternField.text : caseMode;
            const b = mode === "replace" ? replaceField.text : padField.text;
            plan = JSON.parse(win.folder.bulkPreview(paths, mode, a, b, parseInt(startField.text) || 1));
        }
        function apply() {
            if (!changed || !valid)
                return;
            const a = mode === "replace" ? findField.text : mode === "number" ? patternField.text : caseMode;
            const b = mode === "replace" ? replaceField.text : padField.text;
            if (win.folder.bulkApply(paths, mode, a, b, parseInt(startField.text) || 1))
                visible = false;
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        focus: visible
        onVisibleChanged: if (!visible) win.files.focusList()
        Keys.onEscapePressed: visible = false
        onModeChanged: refresh()
        MouseArea {
            anchors.fill: parent
            onClicked: bulkBox.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 460
            height: bulkCard.implicitHeight + 2 * FiliTheme.space4
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            MouseArea { anchors.fill: parent }
            Column {
                id: bulkCard
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    text: Fili.tr("Rename %1 items").replace("%1", bulkBox.plan.length)
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Row {
                    spacing: FiliTheme.space2
                    FiliButton { label: Fili.tr("Replace Text"); primary: bulkBox.mode === "replace"; onClicked: { bulkBox.mode = "replace"; findField.forceFocus(); } }
                    FiliButton { label: Fili.tr("Number"); primary: bulkBox.mode === "number"; onClicked: { bulkBox.mode = "number"; patternField.forceFocus(); } }
                    FiliButton { label: Fili.tr("Change Case"); primary: bulkBox.mode === "case"; onClicked: bulkBox.mode = "case" }
                }
                Column {
                    width: parent.width
                    spacing: FiliTheme.space2
                    visible: bulkBox.mode === "replace"
                    BulkField { id: findField; label: Fili.tr("Find"); onEdited: bulkBox.refresh(); function forceFocus() { forceActiveFocus(); } }
                    BulkField { id: replaceField; label: Fili.tr("Replace with"); onEdited: bulkBox.refresh() }
                }
                Column {
                    width: parent.width
                    spacing: FiliTheme.space2
                    visible: bulkBox.mode === "number"
                    BulkField { id: patternField; label: Fili.tr("Name, with {name} and {n}"); onEdited: bulkBox.refresh(); function forceFocus() { forceActiveFocus(); } }
                    Row {
                        spacing: FiliTheme.space2
                        BulkField { id: startField; width: 120; label: Fili.tr("Start at"); onEdited: bulkBox.refresh() }
                        BulkField { id: padField; width: 160; label: Fili.tr("Digits"); onEdited: bulkBox.refresh() }
                    }
                }
                Row {
                    visible: bulkBox.mode === "case"
                    spacing: FiliTheme.space2
                    FiliButton { label: Fili.tr("lowercase"); primary: bulkBox.caseMode === "lower"; onClicked: { bulkBox.caseMode = "lower"; bulkBox.refresh(); } }
                    FiliButton { label: Fili.tr("UPPERCASE"); primary: bulkBox.caseMode === "upper"; onClicked: { bulkBox.caseMode = "upper"; bulkBox.refresh(); } }
                    FiliButton { label: Fili.tr("Capitalize Words"); primary: bulkBox.caseMode === "title"; onClicked: { bulkBox.caseMode = "title"; bulkBox.refresh(); } }
                }
                Rectangle {
                    width: parent.width
                    height: Math.min(bulkBox.plan.length, 8) * 22 + 2 * FiliTheme.space1
                    radius: FiliTheme.radiusControl
                    color: FiliTheme.background
                    border.width: FiliTheme.borderWidth
                    border.color: FiliTheme.border
                    FiliScrollBar {
                        flick: bulkList
                        anchors { top: bulkList.top; bottom: bulkList.bottom; right: bulkList.right }
                    }
                    ListView {
                        id: bulkList
                        anchors { fill: parent; margins: FiliTheme.space1 }
                        clip: true
                        model: bulkBox.plan
                        boundsBehavior: Flickable.StopAtBounds
                        KineticScroll {}
                        delegate: Item {
                            required property var modelData
                            width: ListView.view.width
                            height: 22
                            Text {
                                anchors { left: parent.left; leftMargin: FiliTheme.space2; right: arrow.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                                text: modelData.from
                                elide: Text.ElideMiddle
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.sizeList
                                color: FiliTheme.textSecondary
                            }
                            Text {
                                id: arrow
                                anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter }
                                text: "→"
                                font.pixelSize: FiliTheme.sizeList
                                color: FiliTheme.muted
                            }
                            Text {
                                anchors { left: arrow.right; leftMargin: FiliTheme.space2; right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                                text: modelData.to === "" ? "—" : modelData.to
                                elide: Text.ElideMiddle
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.sizeList
                                color: !modelData.ok ? FiliTheme.danger : modelData.same ? FiliTheme.muted : FiliTheme.text
                            }
                        }
                    }
                }
                Text {
                    width: parent.width
                    visible: bulkBox.changed && !bulkBox.valid
                    wrapMode: Text.Wrap
                    text: Fili.tr("Some new names are not valid or already exist")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.danger
                }
                Row {
                    anchors.right: parent.right
                    spacing: FiliTheme.space2
                    FiliButton { label: Fili.tr("Cancel"); onClicked: bulkBox.visible = false }
                    FiliButton {
                        label: Fili.tr("Rename")
                        primary: true
                        opacity: bulkBox.changed && bulkBox.valid ? 1 : 0.4
                        onClicked: bulkBox.apply()
                    }
                }
            }
        }
    }
    // A name already exists in the destination of a copy or a move (Rust: signal conflict)
    // (each pane forwards the signal of its folder: the answer goes back to that folder, even if another pane has the
    // keyboard by then)
    function askConflict(model, names, dest) {
        {
            const list = names.split("\n");
            const where = dest.split("/").pop() || "/";
            conflictBox.heading = list.length === 1 ? Fili.tr("“%1” already exists in “%2”.").replace("%1", list[0]).replace("%2", where) : Fili.tr("%1 items already exist in “%2”.").replace("%1", list.length).replace("%2", where);
            conflictBox.body = Fili.tr("Replacing moves the existing item to the Trash (Ctrl+Z brings it back). Keep Both adds “copy” to the name.");
            conflictBox.many = list.length > 1;
            conflictBox.model = model;
            conflictBox.visible = true;
        }
    }
    Rectangle {
        id: conflictBox
        property string heading
        property string body
        property bool many: false
        property var model: null
        function choose(c) {
            visible = false;
            (model || win.folder).resolveConflict(c);
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        focus: visible
        onVisibleChanged: if (visible) forceActiveFocus(); else win.files.focusList()
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter)
                choose("both");
            else if (e.key === Qt.Key_Escape)
                choose("cancel");
            else
                return;
            e.accepted = true;
        }
        MouseArea {
            anchors.fill: parent
            onClicked: conflictBox.choose("cancel")
        }
        Rectangle {
            anchors.centerIn: parent
            width: 380
            height: conflictCard.implicitHeight + 2 * FiliTheme.space4
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Column {
                id: conflictCard
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: conflictBox.heading
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Text {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: conflictBox.body
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
                Row {
                    anchors.right: parent.right
                    spacing: FiliTheme.space2
                    FiliButton {
                        label: Fili.tr("Cancel")
                        onClicked: conflictBox.choose("cancel")
                    }
                    FiliButton {
                        label: conflictBox.many ? Fili.tr("Skip These") : Fili.tr("Skip")
                        onClicked: conflictBox.choose("skip")
                    }
                    FiliButton {
                        label: Fili.tr("Replace")
                        onClicked: conflictBox.choose("replace")
                    }
                    FiliButton {
                        label: Fili.tr("Keep Both")
                        primary: true
                        onClicked: conflictBox.choose("both")
                    }
                }
            }
        }
    }
    // Compression panel ("Compress…" menu): name, format, level, hidden files. The choices are kept for the session.
    component ChoiceRow: Item {
        property var options: []
        property string current
        width: parent ? parent.width : 100
        height: 22
        activeFocusOnTab: true
        function step(d) {
            const i = options.findIndex(o => o.id === current);
            current = options[(i + d + options.length) % options.length].id;
        }
        Keys.onLeftPressed: step(-1)
        Keys.onRightPressed: step(1)
        Keys.onReturnPressed: compressBox.apply()
        Keys.onEnterPressed: compressBox.apply()
        Keys.onEscapePressed: compressBox.visible = false
        Row {
            spacing: FiliTheme.space1
            Repeater {
                model: options
                FiliButton {
                    required property var modelData
                    label: modelData.label
                    primary: modelData.id === current
                    onClicked: { current = modelData.id; parent.parent.forceActiveFocus(); }
                }
            }
        }
        FocusRing {}
    }
    component PasswordField: Rectangle {
        property alias text: input.text
        property alias field: input
        property string label
        property bool revealed: false
        signal accepted()
        signal cancelled()
        width: parent ? parent.width : 100
        height: 26
        radius: FiliTheme.radiusControl
        color: FiliTheme.background
        border.width: FiliTheme.borderWidth
        border.color: input.activeFocus ? FiliTheme.accentColor : FiliTheme.border
        Text {
            visible: input.text === ""
            anchors { left: parent.left; leftMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
            text: parent.label
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.muted
        }
        TextInput {
            id: input
            anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: revealLabel.width + FiliTheme.space3 }
            verticalAlignment: TextInput.AlignVCenter
            clip: true
            echoMode: parent.revealed ? TextInput.Normal : TextInput.Password
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.text
            selectByMouse: true
            onAccepted: parent.accepted()
            Keys.onEscapePressed: parent.cancelled()
        }
        // Show / hide the password being typed
        Text {
            id: revealLabel
            anchors { right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
            text: parent.revealed ? Fili.tr("Hide") : Fili.tr("Show")
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: revealArea.containsMouse ? FiliTheme.text : FiliTheme.muted
            MouseArea {
                id: revealArea
                anchors { fill: parent; margins: -4 }
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: { parent.parent.revealed = !parent.parent.revealed; input.forceActiveFocus(); }
            }
        }
    }
    // Password of an archive to extract (asked when fili-archive says it is protected)
    Rectangle {
        id: passwordBox
        property string paths: ""
        property bool wrong: false
        property var model: null
        function open(list, bad, from) {
            model = from || null;
            paths = list;
            wrong = bad;
            pwField.text = "";
            visible = true;
        }
        function apply() {
            if (pwField.text === "")
                return;
            visible = false;
            (model || win.folder).extract(paths, pwField.text);
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        onVisibleChanged: if (visible) pwField.field.forceActiveFocus(); else win.files.focusList()
        MouseArea {
            anchors.fill: parent
            onClicked: passwordBox.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 380
            height: pwCard.implicitHeight + 2 * FiliTheme.space4
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Column {
                id: pwCard
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: Fili.tr("“%1” is protected by a password").replace("%1", passwordBox.paths.split("\n")[0].split("/").pop())
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Text {
                    visible: passwordBox.wrong
                    width: parent.width
                    text: Fili.tr("Wrong password. Try again.")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
                PasswordField {
                    id: pwField
                    label: Fili.tr("Password")
                    onAccepted: passwordBox.apply()
                    onCancelled: passwordBox.visible = false
                }
                Row {
                    spacing: FiliTheme.space2
                    anchors.right: parent.right
                    FiliButton { label: Fili.tr("Cancel"); onClicked: passwordBox.visible = false }
                    FiliButton { label: Fili.tr("Extract"); primary: true; onClicked: passwordBox.apply() }
                }
            }
        }
    }
    Rectangle {
        id: compressBox
        property string paths: ""
        property string format: "zip"
        property string level: "normal"
        property bool skipHidden: false
        readonly property bool canEncrypt: format === "zip" || format === "7z"
        function open(list) {
            paths = list;
            passField2.text = "";
            nameField.text = win.folder.archiveName(paths);
            visible = true;
        }
        function apply() {
            if (nameField.text.trim() === "")
                return;
            visible = false;
            win.folder.compress(paths, nameField.text, format, level, skipHidden, canEncrypt ? passField2.text : "");
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        onVisibleChanged: if (visible) { nameField.forceActiveFocus(); nameField.selectAll(); } else win.files.focusList()
        MouseArea {
            anchors.fill: parent
            onClicked: compressBox.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 380
            height: compressCard.implicitHeight + 2 * FiliTheme.space4
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Column {
                id: compressCard
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    text: Fili.tr("Compress")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Rectangle {
                    width: parent.width
                    height: 26
                    radius: FiliTheme.radiusControl
                    color: FiliTheme.background
                    border.width: FiliTheme.borderWidth
                    border.color: nameField.activeFocus ? FiliTheme.accentColor : FiliTheme.border
                    TextInput {
                        id: nameField
                        anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2 }
                        verticalAlignment: TextInput.AlignVCenter
                        clip: true
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.text
                        selectByMouse: true
                        KeyNavigation.tab: formatRow
                        onAccepted: compressBox.apply()
                        Keys.onEscapePressed: compressBox.visible = false
                    }
                }
                Text {
                    text: Fili.tr("Format")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
                ChoiceRow {
                    id: formatRow
                    KeyNavigation.tab: levelRow
                    options: [
                        { id: "zip", label: "zip" }, { id: "7z", label: "7z" }, { id: "tar.gz", label: "tar.gz" },
                        { id: "tar.xz", label: "tar.xz" }, { id: "tar.zst", label: "tar.zst" }
                    ]
                    current: compressBox.format
                    onCurrentChanged: compressBox.format = current
                }
                Text {
                    text: Fili.tr("Compression")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
                ChoiceRow {
                    id: levelRow
                    KeyNavigation.tab: hiddenRow
                    options: [
                        { id: "fast", label: Fili.tr("Faster") }, { id: "normal", label: Fili.tr("Balanced") },
                        { id: "best", label: Fili.tr("Smaller") }
                    ]
                    current: compressBox.level
                    onCurrentChanged: compressBox.level = current
                }
                Item {
                    id: hiddenRow
                    width: parent.width
                    height: 22
                    activeFocusOnTab: true
                    KeyNavigation.tab: compressBox.canEncrypt ? passField2.field : nameField
                    function flip() { compressBox.skipHidden = !compressBox.skipHidden; }
                    Keys.onSpacePressed: flip()
                    Keys.onReturnPressed: compressBox.apply()
                    Keys.onEnterPressed: compressBox.apply()
                    Keys.onEscapePressed: compressBox.visible = false
                    Rectangle {
                        id: box
                        width: 14
                        height: 14
                        anchors.verticalCenter: parent.verticalCenter
                        radius: 3
                        color: FiliTheme.background
                        border.width: FiliTheme.borderWidth
                        border.color: compressBox.skipHidden ? FiliTheme.accentColor : FiliTheme.border
                        Text {
                            anchors.centerIn: parent
                            visible: compressBox.skipHidden
                            text: "✓"
                            font.family: FiliTheme.font
                            font.pixelSize: FiliTheme.sizeList
                            color: FiliTheme.accentColor
                        }
                    }
                    Text {
                        anchors { left: box.right; leftMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                        text: Fili.tr("Skip hidden files")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.text
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: { hiddenRow.flip(); hiddenRow.forceActiveFocus(); }
                    }
                    FocusRing {}
                }
                PasswordField {
                    id: passField2
                    visible: compressBox.canEncrypt
                    label: Fili.tr("Password (optional)")
                    onAccepted: compressBox.apply()
                    onCancelled: compressBox.visible = false
                    field.KeyNavigation.tab: nameField
                }
                Text {
                    visible: !compressBox.canEncrypt
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: Fili.tr("Only zip and 7z archives can have a password.")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
                Row {
                    spacing: FiliTheme.space2
                    anchors.right: parent.right
                    FiliButton { label: Fili.tr("Cancel"); onClicked: compressBox.visible = false }
                    FiliButton { label: Fili.tr("Compress"); primary: true; onClicked: compressBox.apply() }
                }
            }
        }
    }
    // "Other…" dialog of Open With / Edit With: search field, the installed applications, and a choice that makes the
    // application the one for every file of this type from now on
    Rectangle {
        id: openWithBox
        property string path: ""
        property bool edit: false
        property bool remember: false
        property var apps: []
        property int index: 0
        readonly property var matches: {
            // Ignores case and accents ("editeur" finds "Éditeur")
            const fold = t => t.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
            const q = fold(searchApp.text.trim());
            return apps.filter(a => q === "" || fold(a.name).indexOf(q) >= 0);
        }
        function open(file, forEdit) {
            path = file;
            edit = forEdit;
            remember = false;
            apps = JSON.parse(win.folder.openWithAll());
            searchApp.text = "";
            index = 0;
            visible = true;
        }
        function apply() {
            const a = matches[index];
            if (!a)
                return;
            visible = false;
            if (remember)
                win.folder.openWithRemember(a.id, path, edit);
            win.folder.openWith(a.id, path);
        }
        function step(d) {
            if (matches.length > 0)
                index = Math.max(0, Math.min(matches.length - 1, index + d));
            appList.positionViewAtIndex(index, ListView.Contain);
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        onVisibleChanged: if (visible) searchApp.forceActiveFocus(); else win.files.focusList()
        MouseArea {
            anchors.fill: parent
            onClicked: openWithBox.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 380
            height: Math.min(parent.height - 2 * FiliTheme.space4, 440)
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            MouseArea { anchors.fill: parent }
            Column {
                anchors { fill: parent; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    elide: Text.ElideMiddle
                    text: (openWithBox.edit ? Fili.tr("Edit “%1” with") : Fili.tr("Open “%1” with")).replace("%1", openWithBox.path.split("/").pop())
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Rectangle {
                    width: parent.width
                    height: 26
                    radius: FiliTheme.radiusControl
                    color: FiliTheme.background
                    border.width: FiliTheme.borderWidth
                    border.color: searchApp.activeFocus ? FiliTheme.accentColor : FiliTheme.border
                    TextInput {
                        id: searchApp
                        anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2 }
                        verticalAlignment: TextInput.AlignVCenter
                        clip: true
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.text
                        selectByMouse: true
                        onTextChanged: openWithBox.index = 0
                        onAccepted: openWithBox.apply()
                        Keys.onEscapePressed: openWithBox.visible = false
                        Keys.onUpPressed: openWithBox.step(-1)
                        Keys.onDownPressed: openWithBox.step(1)
                        Text {
                            visible: searchApp.text === ""
                            anchors.verticalCenter: parent.verticalCenter
                            text: Fili.tr("Search")
                            font: searchApp.font
                            color: FiliTheme.textSecondary
                        }
                    }
                }
                Item {
                    width: parent.width
                    height: parent.height - 3 * FiliTheme.space3 - 26 - 22 - 22 - 20
                    clip: true
                    ListView {
                        id: appList
                        anchors.fill: parent
                        model: openWithBox.matches
                        boundsBehavior: Flickable.StopAtBounds
                        KineticScroll {}
                        delegate: Rectangle {
                            required property var modelData
                            required property int index
                            width: appList.width
                            height: 24
                            radius: FiliTheme.radiusControl
                            color: index === openWithBox.index ? FiliTheme.surfaceActive : rowArea.containsMouse ? FiliTheme.surfaceHover : "transparent"
                            Text {
                                anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2 }
                                verticalAlignment: Text.AlignVCenter
                                elide: Text.ElideRight
                                text: modelData.name
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.size
                                color: FiliTheme.text
                            }
                            MouseArea {
                                id: rowArea
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: { openWithBox.index = index; searchApp.forceActiveFocus(); }
                                onDoubleClicked: openWithBox.apply()
                            }
                        }
                    }
                    Text {
                        visible: openWithBox.matches.length === 0
                        anchors.centerIn: parent
                        text: Fili.tr("No application")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeList
                        color: FiliTheme.textSecondary
                    }
                    FiliScrollBar {
                        flick: appList
                        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
                    }
                }
                Item {
                    id: withRemember
                    width: parent.width
                    height: 22
                    activeFocusOnTab: true
                    function flip() { openWithBox.remember = !openWithBox.remember; }
                    Keys.onSpacePressed: flip()
                    Keys.onReturnPressed: openWithBox.apply()
                    Keys.onEnterPressed: openWithBox.apply()
                    Keys.onEscapePressed: openWithBox.visible = false
                    Rectangle {
                        id: withCheck
                        width: 14
                        height: 14
                        anchors.verticalCenter: parent.verticalCenter
                        radius: 3
                        color: FiliTheme.background
                        border.width: FiliTheme.borderWidth
                        border.color: openWithBox.remember ? FiliTheme.accentColor : FiliTheme.border
                        Text {
                            anchors.centerIn: parent
                            visible: openWithBox.remember
                            text: "✓"
                            font.family: FiliTheme.font
                            font.pixelSize: FiliTheme.sizeList
                            color: FiliTheme.accentColor
                        }
                    }
                    Text {
                        anchors { left: withCheck.right; leftMargin: FiliTheme.space2; right: parent.right; verticalCenter: parent.verticalCenter }
                        elide: Text.ElideRight
                        text: (openWithBox.edit ? Fili.tr("Always edit files of this type (%1) with this application") : Fili.tr("Always open files of this type (%1) with this application")).replace("%1", openWithBox.visible ? win.folder.openWithKind(openWithBox.path) : "")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeList
                        color: FiliTheme.text
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: { withRemember.flip(); withRemember.forceActiveFocus(); }
                    }
                    FocusRing {}
                }
                Row {
                    spacing: FiliTheme.space2
                    anchors.right: parent.right
                    FiliButton { label: Fili.tr("Cancel"); onClicked: openWithBox.visible = false }
                    FiliButton { label: openWithBox.edit ? Fili.tr("Edit") : Fili.tr("Open"); primary: true; onClicked: openWithBox.apply() }
                }
            }
        }
    }
    function ask(heading, body, label, action) {
        confirm.heading = heading;
        confirm.body = body;
        confirm.label = label;
        confirm.action = action;
        confirm.visible = true;
    }
    function askEmpty() {
        ask(Fili.tr("Empty the Trash?"), Fili.tr("Its items will be deleted permanently. This cannot be undone."), Fili.tr("Empty Trash"), () => win.folder.emptyTrash());
    }
    Rectangle {
        id: confirm
        property string heading
        property string body
        property string label
        property var action: () => {}
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        focus: visible
        onVisibleChanged: if (visible) forceActiveFocus(); else win.files.focusList()
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
                visible = false;
                confirm.action();
            } else if (e.key === Qt.Key_Escape)
                visible = false;
            else
                return;
            e.accepted = true;
        }
        MouseArea {
            anchors.fill: parent
            onClicked: confirm.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 340
            height: card.implicitHeight + 2 * FiliTheme.space4
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Column {
                id: card
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                spacing: FiliTheme.space3
                Text {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: confirm.heading
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Text {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: confirm.body
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.textSecondary
                }
                Row {
                    anchors.right: parent.right
                    spacing: FiliTheme.space2
                    FiliButton {
                        label: Fili.tr("Cancel")
                        onClicked: confirm.visible = false
                    }
                    FiliButton {
                        label: confirm.label
                        primary: true
                        onClicked: {
                            confirm.visible = false;
                            confirm.action();
                        }
                    }
                }
            }
        }
    }

    // Information (Ctrl+I): selected items, else the folder shown; the size of folders comes later
    function showInfo() {
        const t = win.files.targets().filter(path => win.files.selected[path]);
        const list = t.length > 0 ? t : [win.folder.path];
        infoCard.rows = JSON.parse(win.folder.info(list.join("\n")));
        infoCard.mode = list.length === 1 ? win.folder.permMode(list[0]) : -1;
        infoCard.path = list[0];
        infoCard.visible = true;
        win.folder.startInfoSize(list.join("\n"));
        if (infoCard.rows.some(r => r[0] === "SHA-256"))
            win.folder.startInfoHash(list[0]);
    }
    Connections {
        target: win.folder
        function onInfoHash(text) {
            const r = infoCard.rows.slice();
            const i = r.findIndex(x => x[0] === "SHA-256");
            if (i >= 0 && infoCard.visible) {
                r[i] = [r[i][0], text];
                infoCard.rows = r;
            }
        }
        function onInfoSize(text) {
            const r = infoCard.rows.slice();
            const i = r.findIndex(x => x[0] === Fili.tr("Size"));
            if (i >= 0 && infoCard.visible) {
                r[i] = [r[i][0], text];
                infoCard.rows = r;
            }
        }
    }
    Rectangle {
        id: infoCard
        property var rows: []
        // Editable permissions (0..511) of the single item shown, -1 if they cannot be changed
        property int mode: -1
        property string path: ""
        function toggleBit(bit) {
            const text = win.folder.setPerm(path, mode ^ bit);
            if (text === "")
                return;
            mode = mode ^ bit;
            const r = rows.slice();
            const i = r.findIndex(x => x[0] === Fili.tr("Permissions"));
            if (i >= 0) {
                r[i] = [r[i][0], text];
                rows = r;
            }
        }
        anchors.fill: parent
        visible: false
        z: 200
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        focus: visible
        onVisibleChanged: if (visible) forceActiveFocus(); else win.files.focusList()
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Escape || (e.key === Qt.Key_I && (e.modifiers & Qt.ControlModifier)))
                visible = false;
            else
                return;
            e.accepted = true;
        }
        MouseArea {
            anchors.fill: parent
            onClicked: infoCard.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 420
            height: grid.implicitHeight + okRow.height + 3 * FiliTheme.space4 + (infoCard.mode >= 0 ? permBox.height + FiliTheme.space3 : 0)
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Grid {
                id: grid
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space4 }
                columns: 2
                columnSpacing: FiliTheme.space3
                rowSpacing: FiliTheme.space2
                Repeater {
                    model: infoCard.rows.length * 2
                    Text {
                        readonly property bool label: index % 2 === 0
                        readonly property string content: infoCard.rows[Math.floor(index / 2)][label ? 0 : 1]
                        width: label ? 110 : grid.width - 110 - FiliTheme.space3
                        horizontalAlignment: label ? Text.AlignRight : Text.AlignLeft
                        wrapMode: Text.WrapAnywhere
                        text: content
                        textFormat: Text.PlainText
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeList
                        font.weight: label ? FiliTheme.weightAccent : Font.Normal
                        color: label ? FiliTheme.textSecondary : FiliTheme.text
                    }
                }
            }
            // Permissions: three rows (owner, group, others) of three read / write / execute boxes
            Column {
                id: permBox
                visible: infoCard.mode >= 0
                anchors { left: parent.left; top: grid.bottom; leftMargin: FiliTheme.space4 + 110 + FiliTheme.space3; topMargin: FiliTheme.space3 }
                spacing: FiliTheme.space1
                Repeater {
                    model: [{ label: Fili.tr("Owner"), shift: 6 }, { label: Fili.tr("Group"), shift: 3 }, { label: Fili.tr("Others"), shift: 0 }]
                    Row {
                        required property var modelData
                        spacing: FiliTheme.space1
                        Text {
                            width: 64
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.label
                            font.family: FiliTheme.font
                            font.pixelSize: FiliTheme.sizeList
                            color: FiliTheme.textSecondary
                        }
                        Repeater {
                            model: [{ ch: "r", bit: 4 }, { ch: "w", bit: 2 }, { ch: "x", bit: 1 }]
                            Rectangle {
                                required property var modelData
                                readonly property int bit: modelData.bit << parent.modelData.shift
                                readonly property bool on: (infoCard.mode & bit) !== 0
                                width: 28
                                height: 22
                                radius: FiliTheme.radiusControl
                                color: on ? FiliTheme.surfaceActive : permArea.containsMouse ? FiliTheme.surfaceHover : FiliTheme.background
                                border.width: FiliTheme.borderWidth
                                border.color: on ? FiliTheme.accentColor : FiliTheme.border
                                Text {
                                    anchors.centerIn: parent
                                    text: modelData.ch
                                    font.family: FiliTheme.mono
                                    font.pixelSize: FiliTheme.sizeList
                                    color: on ? FiliTheme.text : FiliTheme.muted
                                }
                                MouseArea {
                                    id: permArea
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: infoCard.toggleBit(parent.bit)
                                }
                            }
                        }
                    }
                }
            }
            Row {
                id: okRow
                anchors { right: parent.right; bottom: parent.bottom; margins: FiliTheme.space4 }
                FiliButton {
                    label: Fili.tr("OK")
                    primary: true
                    onClicked: infoCard.visible = false
                }
            }
        }
    }

    // Quick Look: the overlay shows the current row of the list, like on the Mac; the arrow keys move the selection
    // here and the overlay follows
    function quickLook() {
        if (win.files.currentIndex >= 0)
            syncQuickLook();
    }
    function syncQuickLook() {
        const i = win.files.currentIndex;
        if (i >= 0 && i < win.files.active.count) {
            quickLookFolder = win.folder.path;
            quickLookLoader.active = true;
            quickLookLoader.item.show(win.folder.pathAt(i), i + 1, win.files.active.count);
        }
    }
    property string quickLookFolder: ""
    Connections {
        target: win.files
        function onCurrentIndexChanged() { if (win.quickLookOpen) win.syncQuickLook(); }
    }
    // Another folder shown (go to, back, sidebar): the overlay closes, its file belongs to the previous one
    Connections {
        target: win.folder
        function onChanged() { if (win.quickLookOpen && win.folder.path !== win.quickLookFolder) quickLookLoader.item.close(); }
    }
    // Created on first use, by URL rather than by type: QuickLook pulls in QtMultimedia (FFmpeg and its codecs) and QtPdf,
    // about 25 MiB that a window never showing it does not load
    Loader {
        id: quickLookLoader
        anchors.fill: parent
        z: 220
        active: false
        source: "QuickLook.qml"
        onLoaded: {
            item.navigate.connect((key, modifiers) => win.files.navigate(key, modifiers));
            item.closed.connect(() => win.files.focusList());
            item.previewable = Qt.binding(() => item.path !== "" && JSON.parse(win.folder.openWithList(item.path)).some(a => a.id === "fili-preview.desktop"));
            item.openInPreview.connect(p => {
                win.folder.openWith("fili-preview.desktop", p);
                item.close();
            });
        }
    }
    readonly property bool quickLookOpen: quickLookLoader.item !== null && quickLookLoader.item.visible

    readonly property bool quickLookSelectable: quickLookOpen && quickLookLoader.item.selectable

    // About Casier (display name of fili-file): icon, name, alias, version and the rest of the card
    function showAbout() {
        aboutCard.rows = JSON.parse(Fili.aboutRows());
        aboutCard.visible = true;
    }
    Rectangle {
        id: aboutCard
        property var rows: []
        anchors.fill: parent
        visible: false
        z: 210
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.7)
        focus: visible
        onVisibleChanged: if (visible) forceActiveFocus(); else win.files.focusList()
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Escape)
                visible = false;
            else
                return;
            e.accepted = true;
        }
        MouseArea {
            anchors.fill: parent
            onClicked: aboutCard.visible = false
        }
        Rectangle {
            anchors.centerIn: parent
            width: 380
            height: aboutColumn.implicitHeight + 2 * FiliTheme.space5
            radius: FiliTheme.radiusWindow
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            MouseArea { anchors.fill: parent }
            Column {
                id: aboutColumn
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space5 }
                spacing: FiliTheme.space3
                // Folder of the default theme (light or dark depending on the theme) carrying the Filigrane logo
                Item {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 96
                    height: 96
                    Image {
                        anchors.fill: parent
                        source: Fili.aboutFolder(FiliTheme.light)
                        sourceSize: Qt.size(192, 192)
                    }
                    Image {
                        width: parent.width * 0.62
                        height: width * 0.24
                        x: (parent.width - width) / 2
                        y: parent.height * 0.52
                        source: Fili.aboutLogo(FiliTheme.light)
                        sourceSize.width: 192
                        fillMode: Image.PreserveAspectFit
                    }
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "Casier"
                    textFormat: Text.PlainText
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeTitle
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Fili.tr("The file manager of Filigrane")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    font.weight: Font.Light
                    color: FiliTheme.textSecondary
                }
                Rectangle { width: parent.width; height: 1; color: FiliTheme.surfaceActive }
                Grid {
                    id: aboutGrid
                    width: parent.width
                    columns: 2
                    columnSpacing: FiliTheme.space3
                    rowSpacing: FiliTheme.space2
                    Repeater {
                        model: aboutCard.rows.length * 2
                        Text {
                            readonly property bool label: index % 2 === 0
                            width: label ? 110 : aboutGrid.width - 110 - FiliTheme.space3
                            horizontalAlignment: label ? Text.AlignRight : Text.AlignLeft
                            wrapMode: Text.WrapAnywhere
                            text: aboutCard.rows[Math.floor(index / 2)][label ? 0 : 1]
                            textFormat: Text.PlainText
                            font.family: FiliTheme.font
                            font.pixelSize: FiliTheme.sizeList
                            font.weight: label ? FiliTheme.weightAccent : Font.Normal
                            color: label ? FiliTheme.textSecondary : FiliTheme.text
                        }
                    }
                }
                Item {
                    width: parent.width
                    height: aboutOk.height
                    FiliButton {
                        id: aboutOk
                        anchors.right: parent.right
                        label: Fili.tr("OK")
                        primary: true
                        onClicked: aboutCard.visible = false
                    }
                }
            }
        }
    }
}
