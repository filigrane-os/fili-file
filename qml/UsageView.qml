// Disk Usage (Locations > Disk Usage for the home folder, View > Disk Usage… or Ctrl+Shift+U for the folder shown): what
// fills it, as a map of tiles sized by the space each item takes (usage.rs scans it in the background), in place of the
// file list. Tiles are coloured by kind; a folder a program makes again by itself
// (caches, node_modules, Rust target…) carries the regenerate mark. Click a folder to go into it, the path at the top or
// Backspace to go back up; click a file to see it in the footer. Right click (or Ctrl+click) marks an item for the
// Trash: "Move to Trash" sends the marked ones through Casier (Undo brings them back). Esc closes.
import QtQuick
import Fili.Files
import Fili.UI

Rectangle {
    id: du
    color: FiliTheme.backgroundDeep

    // Folder scanned (absolute), level shown (relative to it), item under the pointer or chosen, marked items (rel -> true)
    property string root: ""
    property string rel: ""
    property var items: []
    property var focused: null
    property var marked: ({})
    readonly property var markedList: Object.keys(marked)
    // For `fili-file ctl state`
    readonly property bool scanning: usage.scanning
    readonly property int files: usage.files
    // Absolute path of an item of the scan
    function abs(r) {
        return r === "" ? root : (root === "/" ? "/" : root + "/") + r;
    }
    signal closed()
    // Moves the given absolute paths to the Trash (Main: Casier's trash with its Undo); returns the ones that went
    property var trashPaths: null
    // Shows an item in Casier (Main: goes to its folder, selects it)
    property var reveal: null

    DiskUsage {
        id: usage
        onRevChanged: du.relayout()
    }

    // Measures path (Main shows the view)
    function open(path) {
        root = path;
        rel = "";
        items = [];
        focused = null;
        marked = {};
        forceActiveFocus();
        usage.scan(path);
    }
    // Leaves the view (Esc): Main goes back to the folder list
    function close() {
        usage.cancel();
        closed();
    }
    onVisibleChanged: if (visible) relayoutLater.restart(); else usage.cancel()
    function enter(r) {
        rel = r;
        focused = null;
        relayout();
    }
    function up() {
        if (rel === "")
            return;
        enter(rel.indexOf("/") < 0 ? "" : rel.slice(0, rel.lastIndexOf("/")));
    }
    function relayout() {
        if (!visible || usage.scanning) {
            items = [];
            return;
        }
        items = JSON.parse(usage.level(rel, map.width, map.height));
    }
    function toggleMark(r) {
        if (r === "")
            return;
        const m = Object.assign({}, marked);
        if (m[r])
            delete m[r];
        else
            m[r] = true;
        marked = m;
    }
    function trashMarked() {
        if (!trashPaths || markedList.length === 0)
            return;
        const gone = trashPaths(markedList.map(r => abs(r)));
        for (const r of markedList)
            if (gone.indexOf(abs(r)) >= 0)
                usage.forget(r);
        marked = {};
        focused = null;
    }
    // Tint of a kind, from the accent tones of the theme (the same tones as the rest of Filigrane)
    function tint(kind) {
        const name = { video: "cendre", picture: "sauge", audio: "sable", document: "voile", archive: "ardoise", code: "brume" }[kind];
        const t = name ? FiliTheme.accentTones[name] : null;
        // The tones are strings in the theme: alpha() needs a colour
        return t ? FiliTheme.alpha(Qt.color(t[FiliTheme.light ? 2 : 0]), FiliTheme.light ? 0.30 : 0.38) : FiliTheme.surfaceActive;
    }
    readonly property var kinds: [["video", Fili.tr("Videos")], ["picture", Fili.tr("Pictures")], ["audio", Fili.tr("Sound")], ["document", Fili.tr("Documents")], ["archive", Fili.tr("Archives")], ["code", Fili.tr("Code")], ["other", Fili.tr("Other")]]

    Keys.onPressed: e => {
        if (e.key === Qt.Key_Escape)
            close();
        else if (e.key === Qt.Key_Backspace || (e.key === Qt.Key_Up && (e.modifiers & Qt.AltModifier)))
            up();
        else if (e.key === Qt.Key_Delete && markedList.length > 0)
            trashMarked();
        else
            return;
        e.accepted = true;
    }
    // Clicks do not reach the folder list under the overlay
    MouseArea { anchors.fill: parent }

    // Header: the path of the level (each part goes back to it), the totals, Rescan and Done
    Rectangle {
        id: head
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 44
        color: FiliTheme.background
        Rectangle {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: 1
            color: FiliTheme.divider
        }
        Row {
            id: crumbs
            anchors { left: parent.left; leftMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            width: Math.max(0, parent.width - tools.width - (legend.visible ? legend.width + FiliTheme.space5 : 0) - 3 * FiliTheme.space3)
            clip: true
            spacing: FiliTheme.space1
            Repeater {
                model: [""].concat(du.rel === "" ? [] : du.rel.split("/").map((p, i, a) => a.slice(0, i + 1).join("/")))
                Row {
                    required property string modelData
                    required property int index
                    spacing: FiliTheme.space1
                    Text {
                        visible: index > 0
                        text: "›"
                        color: FiliTheme.muted
                        font { family: FiliTheme.font; pixelSize: FiliTheme.size }
                    }
                    Text {
                        objectName: "usage-crumb"
                        text: modelData === "" ? (du.root.split("/").pop() || "/") : modelData.split("/").pop()
                        color: modelData === du.rel ? FiliTheme.text : FiliTheme.textSecondary
                        elide: Text.ElideMiddle
                        width: Math.min(implicitWidth, 220)
                        font { family: FiliTheme.font; pixelSize: FiliTheme.size; weight: modelData === du.rel ? FiliTheme.weightAccent : Font.Normal }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: du.enter(modelData)
                        }
                    }
                }
            }
        }
        // Legend of the kinds, between the path and the buttons (left out when the window is too narrow for it)
        Row {
            id: legend
            visible: head.width - crumbs.implicitWidth - tools.width > implicitWidth + 4 * FiliTheme.space3
            anchors { right: tools.left; rightMargin: FiliTheme.space5; verticalCenter: parent.verticalCenter }
            spacing: FiliTheme.space2
            Repeater {
                model: du.kinds
                Row {
                    required property var modelData
                    spacing: FiliTheme.space1
                    Rectangle { width: 10; height: 10; radius: 2; color: du.tint(modelData[0]); anchors.verticalCenter: parent.verticalCenter }
                    Text { text: modelData[1]; color: FiliTheme.textSecondary; font { family: FiliTheme.font; pixelSize: FiliTheme.sizeSmall } }
                }
            }
        }
        Row {
            id: tools
            anchors { right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            spacing: FiliTheme.space2
            FiliButton { label: Fili.tr("Rescan"); enabledState: !usage.scanning; onClicked: du.open(du.root) }
        }
    }

    // The map
    Item {
        id: map
        anchors { left: parent.left; right: parent.right; top: head.bottom; bottom: foot.top; margins: FiliTheme.space3 }
        onWidthChanged: relayoutLater.restart()
        onHeightChanged: relayoutLater.restart()
        Timer { id: relayoutLater; interval: 60; onTriggered: du.relayout() }

        // While scanning: what has been read so far
        Column {
            visible: usage.scanning
            anchors.centerIn: parent
            spacing: FiliTheme.space3
            FiliSpinner { anchors.horizontalCenter: parent.horizontalCenter; size: 48 }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: Fili.tr("Measuring “%1”…").replace("%1", du.root.split("/").pop() || "/")
                color: FiliTheme.text
                font { family: FiliTheme.font; pixelSize: FiliTheme.size }
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: usage.files > 0 ? Fili.tr("%1 files · %2").replace("%1", usage.files.toLocaleString(Qt.locale(), "f", 0)).replace("%2", usage.bytes) : ""
                color: FiliTheme.textSecondary
                font { family: FiliTheme.font; pixelSize: FiliTheme.sizeSmall }
            }
        }
        Text {
            visible: !usage.scanning && du.items.length === 0 && du.root !== ""
            anchors.centerIn: parent
            text: Fili.tr("This folder is empty")
            color: FiliTheme.textSecondary
            font { family: FiliTheme.font; pixelSize: FiliTheme.size }
        }

        Repeater {
            model: du.items
            Rectangle {
                id: tile
                required property var modelData
                objectName: "usage-tile"
                readonly property bool rest: modelData.rest !== undefined
                readonly property bool isMarked: !rest && du.marked[modelData.path] === true
                readonly property bool hot: area.containsMouse || (du.focused !== null && du.focused.path === modelData.path && !rest)
                x: modelData.x
                y: modelData.y
                width: Math.max(0, modelData.w - 1)
                height: Math.max(0, modelData.h - 1)
                radius: Math.min(FiliTheme.radiusControl, width / 4, height / 4)
                color: du.tint(modelData.kind)
                border.width: isMarked ? 2 : modelData.regen ? 1 : 0
                border.color: isMarked ? FiliTheme.danger : FiliTheme.warning
                // Hover: a light wash over the tile
                Rectangle { anchors.fill: parent; radius: parent.radius; color: FiliTheme.hoverFill; visible: tile.hot }
                Column {
                    visible: tile.width > 56 && tile.height > 30
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space2 }
                    spacing: 1
                    Text {
                        width: parent.width
                        text: tile.rest ? Fili.tr("%1 smaller items").replace("%1", tile.modelData.rest) : (tile.modelData.regen ? "↻ " : "") + tile.modelData.name + (tile.modelData.dir ? "/" : "")
                        elide: Text.ElideRight
                        color: FiliTheme.text
                        font { family: FiliTheme.font; pixelSize: FiliTheme.sizeSmall; weight: tile.modelData.dir ? FiliTheme.weightAccent : Font.Normal }
                    }
                    Text {
                        visible: tile.height > 46
                        width: parent.width
                        text: tile.modelData.sizeText
                        elide: Text.ElideRight
                        color: FiliTheme.textSecondary
                        font { family: FiliTheme.font; pixelSize: FiliTheme.sizeSmall }
                    }
                }
                MouseArea {
                    id: area
                    anchors.fill: parent
                    hoverEnabled: true
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    cursorShape: tile.modelData.dir ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onContainsMouseChanged: if (containsMouse) du.focused = tile.modelData
                    onClicked: m => {
                        if (tile.rest)
                            return;
                        if (m.button === Qt.RightButton || (m.modifiers & Qt.ControlModifier))
                            du.toggleMark(tile.modelData.path);
                        else if (tile.modelData.dir)
                            du.enter(tile.modelData.path);
                        else
                            du.focused = tile.modelData;
                    }
                }
            }
        }
    }

    // Footer: the item under the pointer (or the level), the kinds, and the marked items
    Rectangle {
        id: foot
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 44
        color: FiliTheme.background
        Rectangle {
            anchors { left: parent.left; right: parent.right; top: parent.top }
            height: 1
            color: FiliTheme.divider
        }
        Column {
            anchors { left: parent.left; leftMargin: FiliTheme.space3; right: actions.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            Text {
                objectName: "usage-info"
                width: parent.width
                elide: Text.ElideRight
                color: FiliTheme.text
                font { family: FiliTheme.font; pixelSize: FiliTheme.size }
                text: {
                    const f = du.focused;
                    if (usage.scanning)
                        return Fili.tr("Measuring…");
                    if (f && f.rest === undefined)
                        return f.name + " · " + f.sizeText + (f.dir ? " · " + Fili.tr("%1 files").replace("%1", f.files.toLocaleString(Qt.locale(), "f", 0)) : "") + (f.regen ? " · " + Fili.tr("can be regenerated") : "");
                    const r = JSON.parse(usage.item(du.rel));
                    return r.sizeText === undefined ? "" : Fili.tr("%1 in this folder").replace("%1", r.sizeText) + (r.regenBytes > 0 ? " · " + Fili.tr("%1 can be regenerated").replace("%1", r.regenText) : "");
                }
            }
        }
        Row {
            id: actions
            anchors { right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            spacing: FiliTheme.space2
            FiliButton {
                label: Fili.tr("Show in Casier")
                enabledState: du.focused !== null && du.focused.rest === undefined
                onClicked: {
                    if (du.reveal)
                        du.reveal(du.abs(du.focused.path));
                }
            }
            FiliButton {
                objectName: "usage-trash"
                label: du.markedList.length > 0 ? Fili.tr("Move %1 to Trash").replace("%1", du.markedList.length) : Fili.tr("Move to Trash")
                enabledState: du.markedList.length > 0
                onClicked: du.trashMarked()
            }
        }
    }
}
