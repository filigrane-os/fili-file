// View of the folder, as a list (Name, Size, Modified... columns; a click on a header sorts, a second one reverses the order) or as a
// grid of 64 px icons (name under the icon, two lines at most); same delegate, same selection and shortcuts.
// A selected row: the neutral selection wash of the kit (fili-ui 0.9), text in its usual colour; hover: hoverFill.
// Multiple selection: dragging on the background draws an area, Ctrl+click adds or removes, Shift+click or Shift+arrows extend, Ctrl+A everything. Keyboard: arrows,
// Home/End, Page Up/Down, Enter or Ctrl+Down opens, Backspace or Alt+Up goes to the parent, Space quick look,
// letters = go to the name that starts with them. F2 renames in place (Enter validates, Esc cancels). Dragging the
// selected rows: text/uri-list, droppable on a folder of the list, of the sidebar or in another window.
import QtQuick
import Fili.Files
import Fili.UI

Rectangle {
    id: view
    required property FolderModel folder
    // View shown: "list", "grid" or "columns" (choice kept in the user's state)
    property string viewMode: Fili.viewMode()
    readonly property bool tiles: viewMode === "grid"
    // Column view: this list is one column (names only, a chevron on folders); the parents and the selected folder are beside it
    // Search results come from anywhere below the folder: they are listed full width, without the other columns
    readonly property bool searching: folder !== null && (folder.filter.trim() !== "" || folder.results !== "")
    readonly property bool columns: viewMode === "columns" && !searching
    readonly property Item active: tiles ? grid : list
    readonly property int currentIndex: active.currentIndex
    function setViewMode(mode) {
        if (mode === viewMode)
            return;
        const i = active.currentIndex;
        Fili.setViewMode(mode);
        viewMode = mode;
        active.currentIndex = i;
        if (i >= 0)
            active.positionViewAtIndex(i, ListView.Contain);
        focusList();
    }
    // After a change of sort (either direction) the list starts again from its top; the selection stays
    function scrollTop() {
        Qt.callLater(() => active.positionViewAtBeginning());
    }
    property bool windowActive: true
    signal openRow(int row)
    // The user chose this item (click, arrow keys, typing its name): unlike selectedChanged, never sent for a selection
    // made by the program (landing in a folder, coming back from a subfolder, reload). The save picker fills its name
    // field from it, so navigating never overwrites the name proposed by the application or typed by the user
    signal chosen(string path)
    // A folder opened in a new tab (middle click, Ctrl+double-click)
    signal openInTab(string path)
    signal goUp()
    signal dropped(string urls, string dest, bool copy)
    // Right click (or Menu key): position in this view; row = -1 outside the rows
    signal context(real x, real y)

    color: FiliTheme.background

    // Selected rows: path -> true. anchor: starting row of range selections.
    property var selected: ({})
    property int anchor: 0
    // Search results the user points at, scrolls or selects stop being reordered while the search goes on
    onSelectedChanged: if (Object.keys(selected).length > 0) folder.hold()
    // The pointer is over the list (the pane shows its tools then)
    readonly property bool hovered: hover.hovered
    HoverHandler {
        id: hover
        // A pointer that moves, not one left there while typing
        property point last: Qt.point(-1, -1)
        onHoveredChanged: last = Qt.point(-1, -1)
        onPointChanged: {
            const p = point.position;
            if (hovered && last.x >= 0 && (p.x !== last.x || p.y !== last.y))
                view.folder.hold();
            last = p;
        }
    }
    // Row being renamed (-1: none)
    // PDF and video thumbnails ready since the folder was opened: path -> true
    property var ready: ({})
    Connections {
        target: folder
        function onThumbReady(path) {
            const r = Object.assign({}, view.ready);
            r[path] = true;
            view.ready = r;
        }
    }
    // Pictures of the video under the pointer (icon view): scrubCount of the scrubTotal are in scrubDir
    property string scrubPath: ""
    property string scrubDir: ""
    property int scrubCount: 0
    property int scrubTotal: 0
    Connections {
        target: folder
        function onScrubReady(path, dir, count, total) {
            view.scrubPath = path;
            view.scrubDir = dir;
            view.scrubCount = count;
            view.scrubTotal = total;
        }
    }
    // Description of the selection (status bar), empty when nothing is selected
    readonly property string info: Object.keys(selected).length > 0 ? folder.describe(Object.keys(selected).join("\n")) : ""
    property int renaming: -1
    readonly property bool editing: renaming >= 0
    // End of in-place renaming by a click elsewhere: what was typed is validated (only Esc cancels)
    signal commitEdit()
    function endRename() {
        if (renaming >= 0)
            commitEdit();
        renaming = -1;
    }

    function pick(row) {
        const s = {};
        if (row >= 0 && row < active.count)
            s[folder.pathAt(row)] = true;
        selected = s;
        anchor = row;
    }
    // Image under the cursor during a drag: the names (three at most) and the number of items, prepared on click
    property url dragImage: ""
    Item {
        id: dragPreview
        // Outside the window, but rendered: grabToImage makes the image from it
        x: -4000
        width: 220
        height: stack.implicitHeight + 6
        property var names: []
        property int total: 0
        Column {
            id: stack
            x: 3
            y: 3
            spacing: 3
            Repeater {
                model: dragPreview.names
                delegate: Rectangle {
                    required property string modelData
                    width: 200
                    height: 24
                    radius: FiliTheme.radiusControl
                    color: FiliTheme.surfaceHover
                    border.width: FiliTheme.borderWidth
                    border.color: FiliTheme.accentColor
                    Text {
                        anchors { fill: parent; leftMargin: 8; rightMargin: 8 }
                        verticalAlignment: Text.AlignVCenter
                        elide: Text.ElideMiddle
                        text: parent.modelData
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeList
                        color: FiliTheme.text
                    }
                }
            }
        }
        // Badge with the number of items
        Rectangle {
            visible: dragPreview.total > 1
            x: 200 - 6
            y: -1
            width: Math.max(20, countText.implicitWidth + 10)
            height: 20
            radius: 10
            color: FiliTheme.accentBright
            Text {
                id: countText
                anchors.centerIn: parent
                text: dragPreview.total
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                font.weight: FiliTheme.weightAccent
                color: FiliTheme.backgroundDeep
            }
        }
    }
    function prepareDrag(path) {
        const keys = selected[path] ? Object.keys(selected) : [path];
        dragPreview.names = keys.slice(0, 3).map(p => p.split("/").pop());
        dragPreview.total = keys.length;
        // Wait for the names to be laid out, then an image of the size of the preview
        Qt.callLater(() => dragPreview.grabToImage(r => { view.dragImage = r.url; }, Qt.size(dragPreview.width, dragPreview.height)));
    }
    // Click on the item of this name, once a rename is validated (what a simple click, Ctrl or Shift would have done)
    function clickNamed(name, modifiers) {
        const row = folder.rowOf(name);
        if (row < 0)
            return;
        active.currentIndex = row;
        if (modifiers & Qt.ControlModifier)
            toggle(row);
        else if (modifiers & Qt.ShiftModifier)
            extendTo(row);
        else
            pick(row);
        active.forceActiveFocus();
    }
    // A single row, selected and current
    function select(row) {
        if (row < 0)
            return;
        active.currentIndex = Math.min(row, active.count - 1);
        if (active.currentIndex >= 0)
            active.positionViewAtIndex(active.currentIndex, ListView.Contain);
        pick(active.currentIndex);
    }
    // select() on behalf of the user (keyboard): also tells which item was chosen
    function choose(row) {
        select(row);
        if (row >= 0 && active.currentIndex >= 0)
            chosen(folder.pathAt(active.currentIndex));
    }
    function extendTo(row) {
        if (active.count === 0)
            return;
        active.currentIndex = Math.max(0, Math.min(row, active.count - 1));
        active.positionViewAtIndex(active.currentIndex, ListView.Contain);
        const s = {};
        const from = Math.max(0, Math.min(anchor, active.currentIndex)), to = Math.max(anchor, active.currentIndex);
        for (let i = from; i <= to; i++)
            s[folder.pathAt(i)] = true;
        selected = s;
    }
    function toggle(row) {
        const s = Object.assign({}, selected);
        const p = folder.pathAt(row);
        if (s[p])
            delete s[p];
        else
            s[p] = true;
        selected = s;
        anchor = row;
        active.currentIndex = row;
    }
    function selectAll() {
        const s = {};
        for (let i = 0; i < active.count; i++)
            s[folder.pathAt(i)] = true;
        selected = s;
    }
    function selectPaths(list) {
        const s = {};
        for (const p of list)
            if (p !== "")
                s[p] = true;
        selected = s;
    }
    function invertSelection() {
        const s = {};
        for (let i = 0; i < active.count; i++) {
            const p = folder.pathAt(i);
            if (!selected[p])
                s[p] = true;
        }
        selected = s;
    }
    // Paths targeted by a command: the selection, else the current row
    function targets() {
        const keys = Object.keys(selected);
        if (keys.length > 0)
            return keys;
        return active.currentIndex >= 0 ? [folder.pathAt(active.currentIndex)] : [];
    }
    function targetsText() {
        return targets().join("\n");
    }
    function startRename() {
        if (active.currentIndex >= 0)
            renaming = active.currentIndex;
    }
    // The folder changed under the view: keep only what still exists
    function reloaded() {
        const keep = {};
        for (const p of Object.keys(selected))
            if (folder.has(p))
                keep[p] = true;
        selected = keep;
        if (active.currentIndex < 0 && active.count > 0)
            select(0);
    }
    function dragUris(path) {
        return folder.uris(selected[path] ? Object.keys(selected).join("\n") : path);
    }
    function focusList() {
        active.forceActiveFocus();
    }

    // Columns after the name: shown according to the user's choice (right click on a header), in this order
    readonly property var allColumns: [
        { key: "size", sort: 1, role: "size", label: Fili.tr("Size"), width: 96, align: Text.AlignRight },
        { key: "modified", sort: 2, role: "modified", label: Fili.tr("Modified"), width: 160, align: Text.AlignLeft },
        { key: "kind", sort: 3, role: "kind", label: Fili.tr("Kind"), width: 150, align: Text.AlignLeft },
        { key: "created", sort: 4, role: "created", label: Fili.tr("Created"), width: 160, align: Text.AlignLeft },
        { key: "permissions", sort: 5, role: "perms", label: Fili.tr("Permissions"), width: 110, align: Text.AlignLeft },
        { key: "owner", sort: 6, role: "owner", label: Fili.tr("Owner"), width: 100, align: Text.AlignLeft }
    ]
    property var enabledKeys: Fili.columns().split(",")
    readonly property var enabledCols: columns ? [] : allColumns.filter(c => enabledKeys.indexOf(c.key) >= 0)
    // Columns that fit (a narrow window or pane): the last ones go first, so that the name keeps 200 px with the others at
    // 35 % of their width at least
    readonly property var cols: {
        let room = view.width - 2 * FiliTheme.space2 - 200;
        const out = [];
        for (const c of enabledCols) {
            room -= baseWidth(c) * 0.35;
            if (room < 0)
                break;
            out.push(c);
        }
        return out;
    }
    // Widths chosen by the user (drag the left edge of a header), kept in the state: {key: px}
    property var colWidths: loadWidths()
    function loadWidths() {
        const w = {};
        for (const c of allColumns) {
            const v = parseInt(Fili.uiState("col." + c.key));
            if (v >= minColWidth)
                w[c.key] = Math.min(v, maxColWidth);
        }
        return w;
    }
    readonly property int minColWidth: 56
    readonly property int maxColWidth: 600
    function baseWidth(c) {
        return colWidths[c.key] > 0 ? colWidths[c.key] : c.width;
    }
    // px <= 0: back to the default width; save=false during the drag (the value is kept on release)
    function setColWidth(key, px, save) {
        const w = Object.assign({}, colWidths);
        if (px > 0)
            w[key] = Math.max(minColWidth, Math.min(maxColWidth, Math.round(px)));
        else
            delete w[key];
        colWidths = w;
        if (save !== false)
            Fili.setUiState("col." + key, px > 0 ? String(w[key]) : "");
    }
    readonly property int colsWidth: cols.reduce((a, c) => a + baseWidth(c), 0)
    // Narrow window: the columns shrink to keep 200 px for the name (down to 35 % of their width)
    readonly property real colScale: colsWidth > 0 ? Math.max(0.35, Math.min(1, (view.width - 2 * FiliTheme.space2 - 200) / colsWidth)) : 1
    function colWidth(c) {
        return Math.round(baseWidth(c) * colScale);
    }
    function setColumns(keys) {
        Fili.setColumns(keys.join(","));
        enabledKeys = keys;
    }
    signal headerContext(real x, real y, string key)
    readonly property int pad: FiliTheme.space3
    // Start of the name in a row: margin, icon, gap
    readonly property int nameInset: FiliTheme.space2 + FiliTheme.iconSize + FiliTheme.space2
    readonly property int cellPad: FiliTheme.space3

    // Column headers: small 11, textSecondary; sort column in text with its direction
    Row {
        id: header
        visible: !view.tiles && !view.columns
        x: FiliTheme.space2
        width: view.width - 2 * FiliTheme.space2
        height: view.columns ? 0 : 26
        Repeater {
            model: [{ key: "name", sort: 0, label: Fili.tr("Name"), width: 0, align: Text.AlignLeft }].concat(view.cols)
            delegate: Item {
                id: col
                required property var modelData
                required property int index
                readonly property bool active: view.folder.sortKey === modelData.sort
                width: index === 0 ? header.width - view.colsWidth * view.colScale : view.colWidth(modelData)
                height: header.height
                Text {
                    anchors { fill: parent; leftMargin: col.index === 0 ? view.nameInset : view.cellPad; rightMargin: view.cellPad }
                    verticalAlignment: Text.AlignVCenter
                    horizontalAlignment: col.modelData.align
                    elide: Text.ElideRight
                    text: col.modelData.label + (col.active ? (view.folder.sortDesc ? "  ↓" : "  ↑") : "")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: col.active ? FiliTheme.text : FiliTheme.textSecondary
                }
                Rectangle {
                    visible: col.index > 0
                    anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                    width: 1
                    height: 14
                    color: FiliTheme.divider
                }
                MouseArea {
                    anchors.fill: parent
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: e => {
                        if (e.button === Qt.RightButton) {
                            const p = mapToItem(view, e.x, e.y);
                            view.headerContext(p.x, p.y, col.modelData.key);
                        } else {
                            view.select(view.folder.sortBy(col.modelData.sort, view.currentIndex));
                            view.scrollTop();
                        }
                    }
                }
                // Left edge of a data column: dragging it makes the column wider (to the left) or narrower;
                // a double click restores the default width. The name takes the rest.
                MouseArea {
                    id: grip
                    visible: col.index > 0
                    property real startX: 0
                    property real startWidth: 0
                    anchors { left: parent.left; top: parent.top; bottom: parent.bottom; leftMargin: -4 }
                    width: 9
                    cursorShape: Qt.SplitHCursor
                    onPressed: e => {
                        startX = mapToItem(header, e.x, 0).x;
                        startWidth = view.baseWidth(col.modelData);
                    }
                    onPositionChanged: e => {
                        if (pressed)
                            view.setColWidth(col.modelData.key, startWidth - (mapToItem(header, e.x, 0).x - startX) / view.colScale, false);
                    }
                    onReleased: Fili.setUiState("col." + col.modelData.key, String(view.colWidths[col.modelData.key] || ""))
                    onDoubleClicked: view.setColWidth(col.modelData.key, 0)
                }
            }
        }
    }
    Rectangle {
        visible: !view.tiles
        anchors.top: header.bottom
        width: parent.width
        height: 1
        color: FiliTheme.divider
    }

    // Keyboard input: letters typed less than a second apart
    property string typed: ""
    Timer { id: typedReset; interval: 1000; onTriggered: view.typed = "" }

    // The arrow keys of the Quick Look overlay: the same movement as in the list (Left and Right act as Up and Down in the list view)
    function navigate(key, modifiers) {
        if (!tiles && key === Qt.Key_Left) key = Qt.Key_Up;
        else if (!tiles && key === Qt.Key_Right) key = Qt.Key_Down;
        handleKey({ key: key, modifiers: modifiers, text: "", accepted: false }, tiles ? grid.columns : 1);
    }
    // Keys shared by both views; perRow: number of columns of the grid (1 in list view)
    function handleKey(e, perRow) {
        Fili.keyNav = true;
        const ctrl = e.modifiers & Qt.ControlModifier, alt = e.modifiers & Qt.AltModifier, shift = e.modifiers & Qt.ShiftModifier;
        const count = active.count, cur = active.currentIndex;
        const rowsPerPage = Math.max(1, Math.floor(active.height / (tiles ? grid.cellHeight : FiliTheme.rowHeight)) - 1);
        const move = row => shift ? view.extendTo(row) : view.choose(Math.max(0, Math.min(row, count - 1)));
        if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || (e.key === Qt.Key_Down && (ctrl || alt)))
            view.openRow(cur);
        else if (e.key === Qt.Key_Backspace || (e.key === Qt.Key_Up && (ctrl || alt)))
            view.goUp();
        else if (e.key === Qt.Key_Up)
            move(cur - perRow);
        else if (e.key === Qt.Key_Down)
            move(cur + perRow);
        else if (e.key === Qt.Key_Left && columns)
            view.goUp();
        else if (e.key === Qt.Key_Right && columns) {
            // Into the selected folder (a file is not opened by an arrow)
            const p = view.folder.pathAt(cur);
            if (p !== "" && view.folder.pathIsDir(p))
                view.openRow(cur);
        } else if (e.key === Qt.Key_Left && tiles)
            move(cur - 1);
        else if (e.key === Qt.Key_Right && tiles)
            move(cur + 1);
        else if (e.key === Qt.Key_Menu) {
            const it = active.itemAtIndex(cur);
            const p = it ? it.mapToItem(view, FiliTheme.space4, it.height) : Qt.point(FiliTheme.space6, FiliTheme.space6);
            view.context(p.x, p.y);
        } else if (e.key === Qt.Key_Home)
            move(0);
        else if (e.key === Qt.Key_End)
            move(count - 1);
        else if (e.key === Qt.Key_PageDown)
            move(cur + rowsPerPage * perRow);
        else if (e.key === Qt.Key_PageUp)
            move(cur - rowsPerPage * perRow);
        else if (e.text.length === 1 && e.text >= " " && !ctrl && !alt) {
            view.typed += e.text;
            typedReset.restart();
            view.choose(view.folder.find(view.typed));
        } else
            return;
        e.accepted = true;
    }

    ListView {
        id: list
        visible: !view.tiles
        anchors { top: header.bottom; topMargin: 1 + 2; left: parent.left; right: parent.right; bottom: parent.bottom }
        clip: true
        // The ListView forces x = 0 on its delegates: the margin of the rows is the one of the content
        leftMargin: FiliTheme.space2
        rightMargin: FiliTheme.space2
        model: view.folder
        focus: true
        activeFocusOnTab: true
        keyNavigationEnabled: false
        highlightMoveDuration: 0
        boundsBehavior: Flickable.StopAtBounds
        reuseItems: true
        KineticScroll {}
        onContentYChanged: if (contentY > originY + 1) view.folder.hold()
        // A taller viewport (the window left a column, was resized): back to the top when everything fits, else back in bounds
        onHeightChanged: {
            if (contentHeight <= height)
                contentY = originY;
            else
                returnToBounds();
        }

        BandSelect {
            view: view
            flick: list
        }
        MouseArea {
            id: bgArea
            z: -2
            width: list.width
            height: Math.max(list.height, list.contentHeight)
            acceptedButtons: Qt.RightButton
            onPressed: e => {
                view.pick(-1);
                const p = bgArea.mapToItem(view, e.x, e.y);
                view.context(p.x, p.y);
            }
        }
        // Drop in the folder shown (outside the folder rows)
        DropArea {
            z: -1
            x: 0
            y: 0
            width: list.width
            height: Math.max(list.height, list.contentHeight)
            onDropped: drop => {
                view.dropped(drop.urls.map(u => u.toString()).join("\n"), view.folder.path, DropMode.isCopy(drop));
                drop.acceptProposedAction();
            }
        }

        Keys.onPressed: e => view.handleKey(e, 1)

        delegate: fileDelegate
    }

    GridView {
        id: grid
        visible: view.tiles
        anchors { top: parent.top; topMargin: FiliTheme.space2; left: parent.left; right: parent.right; bottom: parent.bottom }
        clip: true
        cellWidth: 104
        cellHeight: 120
        readonly property int columns: Math.max(1, Math.floor((width - 2 * FiliTheme.space4) / cellWidth))
        // Grid aligned to the left (the GridView lays the cells out from the content margin)
        leftMargin: FiliTheme.space4
        rightMargin: FiliTheme.space4
        model: view.folder
        activeFocusOnTab: true
        keyNavigationEnabled: false
        highlightMoveDuration: 0
        boundsBehavior: Flickable.StopAtBounds
        reuseItems: true
        KineticScroll {}
        onContentYChanged: if (contentY > originY + 1) view.folder.hold()
        // A taller viewport (the window left a column, was resized): back to the top when everything fits, else back in bounds
        onHeightChanged: {
            if (contentHeight <= height)
                contentY = originY;
            else
                returnToBounds();
        }

        BandSelect {
            view: view
            flick: grid
        }
        MouseArea {
            z: -2
            width: grid.width
            height: Math.max(grid.height, grid.contentHeight)
            acceptedButtons: Qt.RightButton
            onPressed: e => {
                view.pick(-1);
                const p = mapToItem(view, e.x, e.y);
                view.context(p.x, p.y);
            }
        }
        DropArea {
            z: -1
            width: grid.width
            height: Math.max(grid.height, grid.contentHeight)
            onDropped: drop => {
                view.dropped(drop.urls.map(u => u.toString()).join("\n"), view.folder.path, DropMode.isCopy(drop));
                drop.acceptProposedAction();
            }
        }

        Keys.onPressed: e => view.handleKey(e, columns)

        delegate: fileDelegate
    }

    Component {
        id: fileDelegate
        Rectangle {
            id: row
            required property int index
            required property string name
            required property string path
            required property bool isDir
            required property var model
            required property string icon
            required property bool hidden
            required property string thumb
            required property bool thumbReady
            required property bool isImage
            required property bool isVideo
            readonly property bool tile: view.tiles
            readonly property bool current: index === view.currentIndex
            readonly property bool sel: view.selected[path] === true
            readonly property bool editing: view.renaming >= 0 && view.renaming === index && row.visible
            readonly property bool stripe: !tile && !view.columns && index % 2 === 1
            width: tile ? grid.cellWidth - FiliTheme.space2 : view.width - 2 * FiliTheme.space2
            height: tile ? grid.cellHeight - FiliTheme.space2 : FiliTheme.rowHeight
            // Contiguous selected rows (list): a single block, rounded at the top of the first and at the bottom of the last
            readonly property bool selAbove: sel && !tile && index > 0 && view.selected[view.folder.pathAt(index - 1)] === true
            readonly property bool selBelow: sel && !tile && index < view.active.count - 1 && view.selected[view.folder.pathAt(index + 1)] === true
            radius: tile ? FiliTheme.radiusControl + 2 : FiliTheme.radiusControl
            topLeftRadius: selAbove ? 0 : radius
            topRightRadius: selAbove ? 0 : radius
            bottomLeftRadius: selBelow ? 0 : radius
            bottomRightRadius: selBelow ? 0 : radius
            color: sel ? (area.containsMouse ? FiliTheme.selectionHover : FiliTheme.selection) : drop.containsDrag ? FiliTheme.selection : area.containsMouse ? FiliTheme.hoverFill : stripe ? FiliTheme.alpha(FiliTheme.surface, 0.55) : "transparent"
            border.width: drop.containsDrag ? 1 : current && view.active.activeFocus && Fili.keyNav ? 1 : 0
            border.color: FiliTheme.accentColor
            readonly property color ink: row.hidden && !sel ? FiliTheme.textSecondary : FiliTheme.text

            function beginRename() {
                input.text = row.path.split("/").pop();
                input.forceActiveFocus();
                const dot = input.text.lastIndexOf(".");
                if (!row.isDir && dot > 0)
                    input.select(0, dot);
                else
                    input.selectAll();
            }
            onEditingChanged: if (editing) beginRename()
            Component.onCompleted: if (editing) beginRename()
            ListView.onReused: if (editing) beginRename()
            GridView.onReused: if (editing) beginRename()

            Image {
                id: img
                visible: !row.tile
                x: FiliTheme.space2
                anchors.verticalCenter: parent.verticalCenter
                width: FiliTheme.iconSize
                height: FiliTheme.iconSize
                sourceSize: Qt.size(FiliTheme.iconSize * 2, FiliTheme.iconSize * 2)
                source: Fili.tint(row.icon, Fili.accent, Fili.light)
                asynchronous: true
                // Gives way to the thumbnail, which would let it show around itself
                opacity: thumbImg.visible ? 0 : row.hidden ? 0.6 : 1
                fillMode: Image.PreserveAspectFit
            }
            // PDF (first page) or video thumbnail, in place of the icon of the type
            Image {
                id: thumbImg
                anchors.fill: img
                visible: !row.tile && status === Image.Ready
                source: row.thumb !== "" && (row.thumbReady || view.ready[row.path]) ? row.thumb + "?" + (view.ready[row.path] ? 1 : 0) : ""
                sourceSize: Qt.size(FiliTheme.iconSize * 2, FiliTheme.iconSize * 2)
                fillMode: Image.PreserveAspectFit
                asynchronous: true
                cache: false
            }
            // Grid: 64 px icon (or thumbnail) and the name below, on two lines at most
            Image {
                id: tileImg
                visible: row.tile
                x: Math.round((row.width - width) / 2)
                y: FiliTheme.space2
                width: 64
                height: 64
                sourceSize: Qt.size(128, 128)
                source: row.tile ? Fili.tint(row.icon, Fili.accent, Fili.light) : ""
                asynchronous: true
                opacity: tileThumb.visible ? 0 : row.hidden ? 0.6 : 1
                fillMode: Image.PreserveAspectFit
            }
            Image {
                id: tileThumb
                anchors.fill: tileImg
                visible: row.tile && status === Image.Ready
                source: row.tile && row.thumb !== "" && (row.thumbReady || view.ready[row.path]) ? row.thumb + "?" + (view.ready[row.path] ? 1 : 0) : ""
                sourceSize: Qt.size(128, 128)
                fillMode: Image.PreserveAspectFit
                asynchronous: true
                cache: false
            }
            // Video: the pointer crossing the tile goes through pictures of its whole length
            readonly property bool scrubbing: tile && isVideo && !editing && area.containsMouse && !area.drag.active
            onScrubbingChanged: scrubbing ? scrubDelay.restart() : (scrubDelay.stop(), view.folder.scrubStop())
            Timer {
                id: scrubDelay
                interval: 200
                onTriggered: view.folder.scrub(row.path)
            }
            Image {
                id: frame
                anchors.fill: tileImg
                visible: row.scrubbing && view.scrubPath === row.path && status === Image.Ready
                readonly property int wanted: Math.max(0, Math.floor(area.mouseX / Math.max(1, area.width) * view.scrubTotal))
                source: row.scrubbing && view.scrubPath === row.path && view.scrubCount > 0 ? "file://" + view.scrubDir + "/" + Math.min(wanted, view.scrubCount - 1) + ".jpg" : ""
                fillMode: Image.PreserveAspectFit
                // Small local files: read at once, so that no blank shows between two pictures
                asynchronous: false
                // Covers the icon of the type
                Rectangle {
                    anchors.fill: parent
                    z: -1
                    color: FiliTheme.backgroundDeep
                    radius: FiliTheme.radiusControl
                }
            }
            Rectangle {
                visible: frame.visible
                x: tileImg.x
                y: tileImg.y + tileImg.height - height
                width: tileImg.width * Math.min(1, Math.max(0, area.mouseX / Math.max(1, area.width)))
                height: 2
                color: FiliTheme.accentColor
            }
            Text {
                visible: row.tile && !row.editing
                x: FiliTheme.space1
                y: tileImg.y + tileImg.height + FiliTheme.space1
                width: row.width - 2 * FiliTheme.space1
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                maximumLineCount: 2
                elide: Text.ElideRight
                text: row.name
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeList
                color: row.ink
            }
            Text {
                anchors { left: img.right; leftMargin: FiliTheme.space2; right: cells.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                visible: !row.tile && !row.editing
                text: row.name
                elide: Text.ElideMiddle
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeList
                color: row.ink
            }
            // In-place rename
            Rectangle {
                x: row.tile ? FiliTheme.space1 : FiliTheme.space2 + FiliTheme.iconSize + FiliTheme.space2 - 4
                y: row.tile ? tileImg.y + tileImg.height + FiliTheme.space1 : 1
                width: row.tile ? row.width - 2 * FiliTheme.space1 : row.width - x - cells.width - FiliTheme.space2
                height: row.tile ? 22 : parent.height - 2
                visible: row.editing
                radius: FiliTheme.radiusControl
                color: FiliTheme.surface
                border.width: FiliTheme.borderWidth
                border.color: FiliTheme.accentColor
                TextInput {
                    id: input
                    objectName: "renameInput"
                    anchors { fill: parent; leftMargin: 4; rightMargin: 4 }
                    verticalAlignment: TextInput.AlignVCenter
                    clip: true
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    color: FiliTheme.text
                    selectionColor: FiliTheme.surfaceActive
                    selectedTextColor: FiliTheme.text
                    function commit() {
                        if (view.renaming < 0 || view.renaming !== row.index)
                            return;
                        view.renaming = -1;
                        if (text !== row.path.split("/").pop()) {
                            const r = view.folder.rename(row.path, text);
                            if (r >= 0)
                                view.select(r);
                        }
                        view.focusList();
                    }
                    // Enter validates and stops there (without it, it goes up to the list, which would open the item)
                    Keys.onReturnPressed: e => { commit(); e.accepted = true; }
                    Keys.onEnterPressed: e => { commit(); e.accepted = true; }
                    Connections {
                        target: view
                        function onCommitEdit() { input.commit(); }
                    }
                    Keys.onEscapePressed: {
                        view.renaming = -1;
                        view.focusList();
                    }
                    onActiveFocusChanged: if (!activeFocus) commit()
                }
            }
            Text {
                visible: view.columns && row.isDir
                anchors { right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                text: "›"
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.textSecondary
            }
            Row {
                id: cells
                visible: !row.tile
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                Repeater {
                    model: row.tile ? [] : view.cols
                    delegate: Text {
                        required property var modelData
                        width: view.colWidth(modelData)
                        leftPadding: view.cellPad
                        rightPadding: view.cellPad
                        horizontalAlignment: modelData.align
                        elide: Text.ElideRight
                        text: row.model[modelData.role]
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeList
                        font.features: { "tnum": 1 }
                        color: row.sel ? FiliTheme.text : FiliTheme.textSecondary
                    }
                }
            }

            // Drag: the selection (or the single row) leaves as text/uri-list
            Item {
                id: ghost
                width: 1
                height: 1
                Drag.active: area.drag.active
                Drag.imageSource: view.dragImage
                Drag.hotSpot: Qt.point(24, 14)
                Drag.dragType: Drag.Automatic
                Drag.supportedActions: Qt.CopyAction | Qt.MoveAction
                Drag.proposedAction: Qt.MoveAction
                Drag.mimeData: area.drag.active ? { "text/uri-list": view.dragUris(row.path) } : ({})
            }
            DropArea {
                id: drop
                anchors.fill: parent
                enabled: row.isDir
                onDropped: d => {
                    view.dropped(d.urls.map(u => u.toString()).join("\n"), row.path, DropMode.isCopy(d));
                    d.acceptProposedAction();
                }
            }
            MouseArea {
                id: area
                anchors.fill: parent
                hoverEnabled: true
                drag.target: ghost
                drag.threshold: 8
                acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                property bool collapse: false
                onPressed: e => {
                    if (e.button === Qt.RightButton) {
                        if (!row.sel) {
                            view.active.currentIndex = row.index;
                            view.pick(row.index);
                        }
                        const p = area.mapToItem(view, e.x, e.y);
                        view.context(p.x, p.y);
                        return;
                    }
                    if (e.button === Qt.MiddleButton) {
                        if (row.isDir)
                            view.openInTab(row.path);
                        return;
                    }
                    Fili.keyNav = false;
                    if (view.renaming >= 0) {
                        // Validate the rename first: the row can change place (sorting), the click is redone by name
                        // The rename can destroy this row: nothing deferred may look anything up from here (view is read now)
                        const list = view, name = row.name, mods = e.modifiers;
                        list.endRename();
                        Qt.callLater(list.clickNamed, name, mods);
                        return;
                    }
                    collapse = false;
                    if (e.modifiers & Qt.ControlModifier)
                        view.toggle(row.index);
                    else if (e.modifiers & Qt.ShiftModifier) {
                        view.active.currentIndex = row.index;
                        view.extendTo(row.index);
                    } else if (!row.sel) {
                        view.active.currentIndex = row.index;
                        view.pick(row.index);
                        view.chosen(row.path);
                    } else {
                        view.active.currentIndex = row.index;
                        // Multiple selection: it shrinks on release if there was no drag
                        collapse = true;
                        view.chosen(row.path);
                    }
                    view.prepareDrag(row.path);
                    view.active.forceActiveFocus();
                }
                onReleased: {
                    if (collapse && !drag.active)
                        view.pick(row.index);
                    collapse = false;
                }
                onDoubleClicked: e => {
                    // Ctrl+click picks: Ctrl+double-click opens a folder in a new tab
                    if ((e.modifiers & Qt.ControlModifier) && row.isDir)
                        view.openInTab(row.path);
                    else
                        view.openRow(row.index);
                }
            }
        }
    }

    FiliScrollBar {
        flick: list
        visible: needed && !view.tiles
        anchors { top: list.top; bottom: list.bottom; right: list.right }
    }
    FiliScrollBar {
        flick: grid
        visible: needed && view.tiles
        anchors { top: grid.top; bottom: grid.bottom; right: grid.right }
    }

    // Dossier vide
    Text {
        anchors.centerIn: view.active
        visible: view.active.count === 0
        text: folder.filter.trim() !== "" && folder.indexing ? Fili.tr("Searching…") : Fili.tr("Empty folder")
        font.family: FiliTheme.font
        font.pixelSize: FiliTheme.size
        color: FiliTheme.textSecondary
    }
}
