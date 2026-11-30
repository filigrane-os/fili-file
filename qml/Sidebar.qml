// Finder-style sidebar: places (home folder, XDG folders, GTK bookmarks, trash) and devices, in foldable sections.
// Same look as the kit's FiliSidebarSection / FiliSidebarRow (fili-ui 0.9, "night ink"): headings in tracked small
// capitals, monochrome glyphs in textSecondary (text on the selected row), the place shown on the neutral selection wash.
// The rows stay local: they carry the drag to reorder favorites, drops of files and the eject button.
import QtQuick
import Fili.Files
import Fili.UI

Rectangle {
    id: side
    property string current
    signal open(string path)
    // A server found on the network was clicked: Connect to Server opens with its address
    signal connectTo(string address)
    // A server of the sidebar was clicked: its shares are listed
    signal openServer(string uri, string name)
    signal dropped(string urls, string dest, bool copy)
    // Right click on a place: its data and the position in the window
    signal context(string path, bool removable, bool frequent, real x, real y)

    color: FiliTheme.backgroundDeep

    // Sections folded by the user (key: the section heading), for the session. Headings fold as in Facteur
    // (app-window.md of the filigrane-ui skill): arrow, then the heading; a click folds or unfolds.
    property var folded: ({})
    function isFolded(key) { return folded[key] === true; }
    function toggle(key) {
        const next = Object.assign({}, folded);
        next[key] = !isFolded(key);
        folded = next;
    }

    ListModel { id: places }
    readonly property string favoritesSection: Fili.tr("Favorites")
    // Drag of a favorite with the mouse: the row picked up and the row it would take the place of (-1: no drag)
    property int dragFrom: -1
    property int dragTo: -1
    // What follows the pointer while a favorite is dragged: its name, its glyph and the pointer's y in the sidebar
    property string dragName: ""
    property string dragGlyph: ""
    property real dragY: 0
    function firstFavorite() {
        for (let i = 0; i < places.count; ++i)
            if (places.get(i).section === favoritesSection)
                return i;
        return -1;
    }
    function lastFavorite() {
        for (let i = places.count - 1; i >= 0; --i)
            if (places.get(i).section === favoritesSection)
                return i;
        return -1;
    }

    // Favorites can be reordered inside their section (Alt+Shift+Up / Down, menu Go): the row the keyboard cursor is on
    // moves one step. The Recents (sorted by use) and the Locations (devices, servers) are not the user's to arrange.
    readonly property bool hasFocus: list.activeFocus
    function canMoveCurrent(delta) {
        const i = list.currentIndex, n = i + delta;
        if (i < 0 || n < 0 || n >= places.count)
            return false;
        const section = places.get(i).section;
        return section === Fili.tr("Favorites") && places.get(n).section === section;
    }
    function moveCurrent(delta) {
        if (!canMoveCurrent(delta))
            return false;
        const path = places.get(list.currentIndex).path, section = places.get(list.currentIndex).section;
        // moveFavorite signals placesChanged: the model is read again before it returns
        if (!Fili.moveFavorite(path, delta))
            return false;
        for (let i = 0; i < places.count; ++i) {
            if (places.get(i).path === path && places.get(i).section === section) {
                list.currentIndex = i;
                break;
            }
        }
        return true;
    }
    function reload() {
        places.clear();
        JSON.parse(Fili.places(side.hex(FiliTheme.textSecondary), side.hex(FiliTheme.text))).forEach(p => places.append(p));
    }
    // '#rrggbb' of a theme colour (the glyph files are drawn opaque)
    function hex(c) {
        const h = v => ("0" + Math.round(v * 255).toString(16)).slice(-2);
        return "#" + h(c.r) + h(c.g) + h(c.b);
    }
    Component.onCompleted: reload()
    Connections {
        target: Fili
        function onPlacesChanged() {
            side.reload();
        }
    }
    // The glyphs are drawn in the text colours: a new theme (or mode) needs new files
    Connections {
        target: FiliTheme
        function onTextSecondaryChanged() { side.reload(); }
        function onTextChanged() { side.reload(); }
    }

    ListView {
        id: list
        anchors.fill: parent
        anchors.topMargin: FiliTheme.space1
        // The rows are inset px from the edge (the ListView forces x = 0 on its delegates: the margin is the content's)
        readonly property int inset: FiliTheme.space2 + 2
        leftMargin: inset
        rightMargin: inset
        anchors.bottomMargin: FiliTheme.space2
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: places
        keyNavigationEnabled: true
        spacing: 0
        activeFocusOnTab: true
        highlightMoveDuration: 0
        KineticScroll {}
        // Drop a folder between places (or in the empty space): add it to the favorites
        DropArea {
            z: -1
            width: list.width
            height: Math.max(list.height, list.contentHeight)
            onDropped: d => {
                // addFavorite expects a path, not a file:// URL
                d.urls.forEach(u => Fili.addFavorite(decodeURIComponent(u.toString().replace(/^file:\/\//, ""))));
                d.acceptProposedAction();
            }
        }
        section.property: "section"
        // Heading: room above it (space4), then a row of sideRowHeight with the fold arrow and the name
        section.delegate: Item {
            id: head
            required property string section
            readonly property bool open: !side.isFolded(section)
            width: ListView.view.width - 2 * list.inset
            height: FiliTheme.sideRowHeight + FiliTheme.space4
            Rectangle {
                id: headBg
                anchors { fill: parent; topMargin: FiliTheme.space4 }
                radius: FiliTheme.radiusControl
                color: headArea.containsMouse ? FiliTheme.hoverFill : "transparent"
            }
            // Title in tracked small capitals, aligned on the glyphs of the rows (kit: FiliSidebarSection)
            Text {
                anchors { left: parent.left; leftMargin: FiliTheme.margin - 2 - list.inset; right: arrow.visible ? arrow.left : parent.right; rightMargin: FiliTheme.space2; verticalCenter: headBg.verticalCenter }
                text: head.section.toUpperCase()
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeLabel
                font.weight: FiliTheme.weightAccent
                font.letterSpacing: 1.4
                color: FiliTheme.muted
            }
            // Fold arrow on the right: always while folded, under the pointer otherwise
            Text {
                id: arrow
                visible: headArea.containsMouse || !head.open
                anchors { right: parent.right; rightMargin: FiliTheme.space1; verticalCenter: headBg.verticalCenter }
                text: head.open ? "▾" : "▸"
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.muted
            }
            MouseArea {
                id: headArea
                anchors { fill: parent; topMargin: FiliTheme.space4 }
                hoverEnabled: true
                onClicked: side.toggle(head.section)
            }
            Accessible.role: Accessible.Button
            Accessible.name: head.section
        }
        // A row is an item of sideRowHeight + 4 holding its background (1 px from the top and bottom: a hairline
        // between rows, the background of the current place does not touch the hover one); a folded row has no height
        delegate: Item {
            id: row
            // The favorite being dragged
            opacity: side.dragFrom === index ? 0.35 : 1
            required property string name
            required property string path
            required property string dev
            required property bool removable
            required property bool indent
            required property string section
            required property string mono
            required property string monoBright
            required property bool full
            required property int index
            readonly property bool sel: path !== "" && path === side.current
            readonly property bool folded: side.isFolded(section)
            width: ListView.view.width - 2 * list.inset
            height: folded ? 0 : FiliTheme.sideRowHeight + 4
            visible: !folded
            Rectangle {
                anchors { fill: parent; topMargin: 1; bottomMargin: 1 }
                radius: FiliTheme.radiusControl
                color: row.sel ? (area.containsMouse ? FiliTheme.selectionHover : FiliTheme.selection) : area.containsMouse || drop.containsDrag || (side.dragFrom >= 0 && side.dragTo === row.index && side.dragTo !== side.dragFrom) ? FiliTheme.hoverFill : "transparent"
                border.width: drop.containsDrag || (list.activeFocus && Fili.keyNav && row.ListView.isCurrentItem) ? 1 : 0
                border.color: FiliTheme.accentColor
            }

            Image {
                id: img
                // A share of a server sits under the server's row, indented
                x: FiliTheme.margin - list.inset + (row.indent ? 14 : 0)
                anchors.verticalCenter: parent.verticalCenter
                width: 16
                height: 16
                sourceSize: Qt.size(32, 32)
                source: row.sel ? row.monoBright : row.mono
            }
            // Full trash: badge on the glyph (the full glyph is hardly distinguishable at 16 px)
            Rectangle {
                visible: row.full
                x: img.x + img.width - 6
                y: img.y - 1
                width: 7
                height: 7
                radius: 3.5
                color: FiliTheme.accentBright
                border.width: FiliTheme.borderWidth
                border.color: row.sel ? Qt.tint(FiliTheme.backgroundDeep, FiliTheme.selection) : FiliTheme.backgroundDeep
            }
            Text {
                anchors { left: img.right; leftMargin: FiliTheme.space2 + 2; right: eject.visible ? eject.left : parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                text: row.name
                opacity: row.dev !== "" && row.path === "" ? 0.6 : 1
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.text
            }
            // Eject a mounted volume; forget a remembered server (not connected)
            Text {
                id: eject
                z: 2 // above the click area of the row, declared further down
                visible: row.dev !== "" && (row.path !== "" || row.dev.startsWith("srv:"))
                anchors { right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                text: row.path === "" ? "✕" : "⏏"
                font.pixelSize: FiliTheme.size
                color: ejectArea.containsMouse ? FiliTheme.text : FiliTheme.textSecondary
                MouseArea {
                    id: ejectArea
                    anchors { fill: parent; margins: -6 }
                    hoverEnabled: true
                    onClicked: Fili.unmountVolume(row.dev)
                }
            }
            DropArea {
                id: drop
                anchors.fill: parent
                enabled: row.path !== "nearby:" && row.path !== "network:"
                onDropped: d => {
                    side.dropped(d.urls.map(u => u.toString()).join("\n"), row.path, DropMode.isCopy(d));
                    d.acceptProposedAction();
                }
            }
            // Where the dragged favorite would land: a line on the edge it would be inserted against
            Rectangle {
                visible: side.dragFrom >= 0 && side.dragTo === row.index && side.dragTo !== side.dragFrom
                z: 3
                height: 2
                radius: 1
                color: FiliTheme.accentColor
                anchors { left: parent.left; right: parent.right; top: side.dragTo < side.dragFrom ? parent.top : undefined; bottom: side.dragTo > side.dragFrom ? parent.bottom : undefined }
            }
            MouseArea {
                id: area
                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                // A favorite is picked up after a few pixels of vertical movement; the list must not scroll with it
                property bool reordering: false
                property bool dragged: false
                property real pressY: 0
                preventStealing: reordering
                cursorShape: reordering ? Qt.ClosedHandCursor : Qt.ArrowCursor
                onPressed: e => {
                    reordering = false;
                    dragged = false;
                    pressY = area.mapToItem(list.contentItem, e.x, e.y).y;
                }
                onPositionChanged: e => {
                    if (!pressed || row.section !== side.favoritesSection)
                        return;
                    const p = area.mapToItem(list.contentItem, e.x, e.y);
                    if (!reordering && Math.abs(p.y - pressY) > 6) {
                        reordering = true;
                        side.dragFrom = row.index;
                        side.dragName = row.name;
                        side.dragGlyph = row.monoBright;
                    }
                    if (reordering) {
                        side.dragY = area.mapToItem(side, e.x, e.y).y;
                        const i = list.indexAt(p.x, p.y);
                        // Only inside the section: the position over a heading or another section stays at its end
                        side.dragTo = i < 0 ? (p.y < pressY ? side.firstFavorite() : side.lastFavorite()) : Math.max(side.firstFavorite(), Math.min(side.lastFavorite(), i));
                    }
                }
                onReleased: {
                    if (reordering) {
                        dragged = true;
                        const to = side.dragTo - side.firstFavorite();
                        const from = side.dragFrom;
                        reordering = false;
                        side.dragFrom = -1;
                        side.dragTo = -1;
                        if (to >= 0 && Fili.moveFavoriteTo(row.path, to)) {
                            // The model was read again: the row follows the favorite
                            for (let i = 0; i < places.count; ++i)
                                if (places.get(i).path === row.path && places.get(i).section === side.favoritesSection) {
                                    list.currentIndex = i;
                                    break;
                                }
                        }
                    }
                }
                onCanceled: {
                    reordering = false;
                    side.dragFrom = -1;
                    side.dragTo = -1;
                }
                onClicked: e => {
                    // The release that ends a drag is not a click on the place
                    if (dragged) {
                        dragged = false;
                        return;
                    }
                    if (e.button === Qt.RightButton) {
                        if (row.path !== "" && row.path !== "nearby:" && row.path !== "network:") {
                            const p = area.mapToItem(null, e.x, e.y);
                            side.context(row.path, row.removable, row.section === Fili.tr("Recents"), p.x, p.y);
                        }
                        return;
                    }
                    Fili.keyNav = false;
                    list.currentIndex = row.index;
                    if (row.dev.startsWith("find:"))
                        side.connectTo(row.dev.slice(5));
                    else if (row.dev.startsWith("srv:smb://"))
                        side.openServer(row.dev.slice(4), row.name);
                    else if (row.path === "")
                        Fili.mountVolume(row.dev);
                    else
                        side.open(row.path);
                }
            }
        }
        Keys.onPressed: e => {
            Fili.keyNav = true;
            // Up and down skip the rows of folded sections
            if (e.key === Qt.Key_Up || e.key === Qt.Key_Down) {
                const step = e.key === Qt.Key_Up ? -1 : 1;
                let i = currentIndex + step;
                while (i >= 0 && i < places.count && side.isFolded(places.get(i).section))
                    i += step;
                if (i >= 0 && i < places.count)
                    currentIndex = i;
                e.accepted = true;
                return;
            }
            if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) && currentIndex >= 0) {
                const p = places.get(currentIndex);
                if (p.dev.startsWith("find:"))
                    side.connectTo(p.dev.slice(5));
                else if (p.dev.startsWith("srv:smb://"))
                    side.openServer(p.dev.slice(4), p.name);
                else if (p.path === "")
                    Fili.mountVolume(p.dev);
                else
                    side.open(p.path);
                e.accepted = true;
            }
        }
    }
    FiliScrollBar {
        flick: list
        anchors { top: list.top; bottom: list.bottom; right: list.right }
    }
    // The favorite being dragged, under the pointer, over the list
    Rectangle {
        visible: side.dragFrom >= 0
        z: 100
        x: list.inset
        width: side.width - 2 * list.inset
        height: FiliTheme.sideRowHeight
        y: Math.max(0, Math.min(side.height - height, side.dragY - height / 2))
        radius: FiliTheme.radiusControl
        color: Qt.tint(FiliTheme.backgroundDeep, FiliTheme.selectionPressed)
        border.width: FiliTheme.borderWidth
        border.color: FiliTheme.border
        opacity: 0.95
        Image {
            x: FiliTheme.margin - list.inset
            anchors.verticalCenter: parent.verticalCenter
            width: 16
            height: 16
            sourceSize: Qt.size(32, 32)
            source: side.dragGlyph
        }
        Text {
            anchors { left: parent.left; leftMargin: FiliTheme.margin - list.inset + 16 + FiliTheme.space2 + 2; right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
            text: side.dragName
            elide: Text.ElideRight
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.text
        }
    }
}
