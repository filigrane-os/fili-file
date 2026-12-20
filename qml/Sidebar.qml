// Finder-style sidebar on the kit (FiliSidebar, FiliSidebarSection, FiliSidebarRow): places (home folder, XDG folders, GTK
// bookmarks, trash) and devices, in foldable sections. The rows are the kit's: a glyph file drawn in the accent colours, the
// eject button as a trailing button, files dropped on a row, the favorites picked up and moved with the mouse. Folded to a rail
// (FiliSidebar.folded) each place is its icon, the name in the tooltip.
import QtQuick
import Fili.Files
import Fili.UI

FiliSidebar {
    id: side
    property string current
    signal open(string path)
    // A place opened in a new tab (Ctrl+click, middle click)
    signal openInTab(string path)
    // A server found on the network was clicked: Connect to Server opens with its address
    signal connectTo(string address)
    // A server of the sidebar was clicked: its shares are listed
    signal openServer(string uri, string name)
    signal dropped(string urls, string dest, bool copy)
    // Right click on a place: its data and the position in the window
    signal context(string path, bool removable, bool frequent, real x, real y)

    // Sections folded by the user (key: the section heading), for the session
    property var foldedSections: ({})
    function isFolded(key) { return foldedSections[key] === true; }
    function toggle(key) {
        const next = Object.assign({}, foldedSections);
        next[key] = !isFolded(key);
        foldedSections = next;
    }

    // The places, as the application gives them: {section, name, path, dev, removable, indent, mono, monoBright, full}
    property var places: []
    readonly property var sections: {
        const out = [];
        for (const p of places)
            if (!out.includes(p.section))
                out.push(p.section);
        return out;
    }
    readonly property string favoritesSection: Fili.tr("Favorites")
    // The keyboard cursor: an index of `places` (-1: none); it shows once the keyboard has been used
    property int cursor: -1
    activeFocusOnTab: true
    function atCursor(i) { return side.activeFocus && Fili.keyNav && side.cursor === i; }

    // Drag of a favorite with the mouse: the row picked up and the row it would take the place of (-1: no drag)
    property int dragFrom: -1
    property int dragTo: -1
    property string dragName: ""
    property string dragGlyph: ""
    property real dragY: 0
    // The rows of the favorites, by index of `places`, to find the one under the pointer
    property var favRows: ({})
    function firstFavorite() {
        for (let i = 0; i < places.length; ++i)
            if (places[i].section === favoritesSection)
                return i;
        return -1;
    }
    function lastFavorite() {
        for (let i = places.length - 1; i >= 0; --i)
            if (places[i].section === favoritesSection)
                return i;
        return -1;
    }
    function favoriteAt(yInContent) {
        for (const k in favRows) {
            const it = favRows[k];
            if (!it || !it.visible)
                continue;
            const top = it.mapToItem(side.flick.contentItem, 0, 0).y;
            if (yInContent >= top && yInContent < top + it.height)
                return Number(k);
        }
        return -1;
    }

    // The end of a drag. Here and not in the row: the move reads the model again, which destroys the row that was dragged
    function finishDrag(path) {
        const to = dragTo - firstFavorite();
        dragFrom = -1;
        dragTo = -1;
        if (to < 0 || !Fili.moveFavoriteTo(path, to))
            return;
        // The cursor follows the favorite
        for (let i = 0; i < places.length; ++i)
            if (places[i].path === path && places[i].section === favoritesSection) {
                cursor = i;
                break;
            }
    }

    // Favorites can be reordered inside their section (Alt+Shift+Up / Down, menu Go): the row the keyboard cursor is on
    // moves one step. The Recents (sorted by use) and the Locations (devices, servers) are not the user's to arrange.
    readonly property bool hasFocus: side.activeFocus
    function canMoveCurrent(delta) {
        const i = cursor, n = i + delta;
        if (i < 0 || n < 0 || n >= places.length)
            return false;
        const section = places[i].section;
        return section === favoritesSection && places[n].section === section;
    }
    function moveCurrent(delta) {
        if (!canMoveCurrent(delta))
            return false;
        const path = places[cursor].path, section = places[cursor].section;
        // moveFavorite signals placesChanged: the model is read again before it returns
        if (!Fili.moveFavorite(path, delta))
            return false;
        for (let i = 0; i < places.length; ++i) {
            if (places[i].path === path && places[i].section === section) {
                cursor = i;
                break;
            }
        }
        return true;
    }
    function reload() {
        places = JSON.parse(Fili.places(side.hex(FiliTheme.accentColor), side.hex(FiliTheme.accentBright)));
        if (cursor >= places.length)
            cursor = places.length - 1;
    }
    // '#rrggbb' of a theme colour (the glyph files are drawn opaque)
    function hex(c) {
        const h = v => ("0" + Math.round(v * 255).toString(16)).slice(-2);
        return "#" + h(c.r) + h(c.g) + h(c.b);
    }
    // What a click or Enter on a place does
    function activate(p) {
        if (p.dev.startsWith("find:"))
            side.connectTo(p.dev.slice(5));
        else if (p.dev.startsWith("srv:smb://"))
            side.openServer(p.dev.slice(4), p.name);
        else if (p.path === "")
            Fili.mountVolume(p.dev);
        else
            side.open(p.path);
    }
    Component.onCompleted: reload()
    Connections {
        target: Fili
        function onPlacesChanged() {
            side.reload();
        }
    }
    // The glyphs are drawn in the accent colours: a new accent (or theme, or mode) needs new files
    Connections {
        target: FiliTheme
        function onAccentColorChanged() { side.reload(); }
        function onAccentBrightChanged() { side.reload(); }
    }

    // Drop a folder between places (or in the empty space): add it to the favorites
    DropArea {
        parent: side
        anchors.fill: parent
        z: -1
        onDropped: d => {
            // addFavorite expects a path, not a file:// URL
            d.urls.forEach(u => Fili.addFavorite(decodeURIComponent(u.toString().replace(/^file:\/\//, ""))));
            d.acceptProposedAction();
        }
    }

    Keys.onPressed: e => {
        Fili.keyNav = true;
        if (e.key === Qt.Key_Up || e.key === Qt.Key_Down) {
            // Up and down skip the rows of folded sections (on a rail nothing is folded away)
            const step = e.key === Qt.Key_Up ? -1 : 1;
            let i = cursor + step;
            while (i >= 0 && i < places.length && !side.folded && side.isFolded(places[i].section))
                i += step;
            if (i >= 0 && i < places.length)
                cursor = i;
            else if (cursor < 0 && places.length > 0)
                cursor = 0;
            e.accepted = true;
        } else if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) && cursor >= 0) {
            side.activate(places[cursor]);
            e.accepted = true;
        }
    }

    Repeater {
        model: side.sections
        delegate: FiliSidebarSection {
            id: sec
            required property string modelData
            title: modelData
            autoFold: false
            folded: side.isFolded(modelData)
            onToggled: side.toggle(modelData)
            Repeater {
                model: side.places.map((p, i) => ({ p: p, i: i })).filter(x => x.p.section === sec.modelData)
                delegate: FiliSidebarRow {
                    id: row
                    required property var modelData
                    readonly property var place: modelData.p
                    readonly property int at: modelData.i
                    label: place.name
                    iconSource: selected ? place.monoBright : place.mono
                    // A FiliIcon chosen by the user (Change Icon…) takes the place of the theme icon
                    iconName: place.kit || ""
                    selected: place.path !== "" && place.path === side.current
                    // A share of a server sits under the server's row, indented
                    indent: place.indent ? 14 : 0
                    badge: place.full
                    dim: place.dev !== "" && place.path === ""
                    cursor: side.atCursor(at)
                    dropEnabled: !/^[a-z]+:$/.test(place.path)
                    reorderable: place.section === side.favoritesSection
                    dragging: side.dragFrom === at
                    insertMark: side.dragFrom >= 0 && side.dragTo === at && side.dragTo !== side.dragFrom ? (side.dragTo < side.dragFrom ? -1 : 1) : 0
                    Component.onCompleted: if (reorderable) side.favRows[at] = row
                    Component.onDestruction: if (side.favRows[at] === row) delete side.favRows[at]
                    onClicked: { Fili.keyNav = false; side.cursor = at; side.activate(place); }
                    // Ctrl+click or middle click on a folder: a new tab; anything else goes on to the row
                    MouseArea {
                        anchors.fill: parent
                        z: 10
                        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                        onPressed: e => {
                            const tab = e.button === Qt.MiddleButton || (e.modifiers & Qt.ControlModifier);
                            e.accepted = tab && row.place.path !== "" && !/^[a-z]+:/.test(row.place.path);
                        }
                        onClicked: side.openInTab(row.place.path)
                    }
                    onContextRequested: (x, y) => {
                        if (place.path !== "" && !/^[a-z]+:$/.test(place.path))
                            side.context(place.path, place.removable, place.section === Fili.tr("Recents"), x, y);
                    }
                    onDropped: d => side.dropped(d.urls.map(u => u.toString()).join("\n"), place.path, DropMode.isCopy(d))
                    onReorderStarted: {
                        side.dragFrom = at;
                        side.dragName = place.name;
                        side.dragGlyph = place.monoBright;
                    }
                    onReorderMoved: (yContent, ySide) => {
                        side.dragY = ySide;
                        const i = side.favoriteAt(yContent);
                        // Only inside the section: the position over a heading or another section stays at its end
                        side.dragTo = i < 0 ? (yContent < side.favRows[side.dragFrom].mapToItem(side.flick.contentItem, 0, 0).y ? side.firstFavorite() : side.lastFavorite()) : Math.max(side.firstFavorite(), Math.min(side.lastFavorite(), i));
                    }
                    onReorderFinished: side.finishDrag(place.path)
                    onReorderCanceled: { side.dragFrom = -1; side.dragTo = -1; }
                    // Eject a mounted volume; forget a remembered server (not connected)
                    trailing: [
                        FiliIconButton {
                            visible: place.dev !== "" && (place.path !== "" || place.dev.startsWith("srv:"))
                            width: 22
                            height: 22
                            iconSize: 14
                            name: place.path === "" ? "x" : "eject"
                            tip: place.path === "" ? Fili.tr("Forget") : Fili.tr("Eject")
                            onClicked: Fili.unmountVolume(place.dev)
                        }
                    ]
                }
            }
        }
    }

    // The favorite being dragged, under the pointer, over the list
    Rectangle {
        parent: side
        visible: side.dragFrom >= 0
        z: 100
        x: FiliTheme.space2 + 2
        width: side.width - 2 * (FiliTheme.space2 + 2)
        height: FiliTheme.sideRowHeight
        y: Math.max(0, Math.min(side.height - height, side.dragY - height / 2))
        radius: FiliTheme.radiusControl
        color: Qt.tint(FiliTheme.backgroundDeep, FiliTheme.selectionPressed)
        border.width: FiliTheme.borderWidth
        border.color: FiliTheme.border
        opacity: 0.95
        Image {
            x: FiliTheme.margin - (FiliTheme.space2 + 2)
            anchors.verticalCenter: parent.verticalCenter
            width: 16
            height: 16
            sourceSize: Qt.size(32, 32)
            source: side.dragGlyph
        }
        Text {
            anchors { left: parent.left; leftMargin: FiliTheme.margin - (FiliTheme.space2 + 2) + 16 + FiliTheme.space2 + 2; right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
            text: side.dragName
            elide: Text.ElideRight
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.text
        }
    }
}
