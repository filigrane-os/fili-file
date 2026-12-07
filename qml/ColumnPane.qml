// One column of the column view: the content of a folder, one line per item (icon, name, a chevron on folders), read once
// (`rev` makes it read again). Used for the parents of the folder shown, and for the content of the selected folder; the
// folder shown itself is the FileList, so that selection, renaming, drag and the operations work there as in the list.
// `current`: path of the item to show as selected (the next column's folder). A click asks `picked(path, isDir)`.
import QtQuick
import Fili.Files
import Fili.UI

Rectangle {
    id: pane
    property string folderPath: ""
    property string current: ""
    property bool showHidden: false
    property int sortKey: 0
    property bool sortDesc: false
    property int rev: 0
    signal picked(string path, bool isDir)

    color: FiliTheme.background
    clip: true

    // A string: reading the folder again leaves the list (and its scroll) alone when nothing changed
    readonly property string listing: {
        pane.rev;
        return pane.folderPath === "" ? "[]" : Fili.listFolder(pane.folderPath, pane.showHidden, pane.sortKey, pane.sortDesc);
    }
    readonly property var items: {
        try {
            return JSON.parse(pane.listing);
        } catch (e) {
            return [];
        }
    }

    ListView {
        id: list
        anchors { fill: parent; rightMargin: 1 }
        leftMargin: FiliTheme.space2
        rightMargin: FiliTheme.space2
        topMargin: FiliTheme.space2
        model: pane.items
        boundsBehavior: Flickable.StopAtBounds
        reuseItems: true
        KineticScroll {}
        // The parent column opens on the item that leads to the next one
        function reveal() {
            for (let i = 0; i < pane.items.length; i++)
                if (pane.items[i].path === pane.current) {
                    positionViewAtIndex(i, ListView.Contain);
                    return;
                }
        }
        onModelChanged: Qt.callLater(reveal)
        Component.onCompleted: Qt.callLater(reveal)
        delegate: Rectangle {
            id: row
            required property var modelData
            readonly property bool sel: modelData.path === pane.current
            width: list.width - 2 * FiliTheme.space2
            height: FiliTheme.rowHeight
            radius: FiliTheme.radiusControl
            color: sel ? FiliTheme.selection : area.containsMouse ? FiliTheme.hoverFill : "transparent"
            Image {
                id: img
                x: FiliTheme.space2
                anchors.verticalCenter: parent.verticalCenter
                width: FiliTheme.iconSize
                height: width
                sourceSize: Qt.size(width, height)
                source: Fili.tint(row.modelData.icon, Fili.accent, Fili.light)
                opacity: row.modelData.hidden ? 0.6 : 1
                asynchronous: true
            }
            Text {
                anchors { left: img.right; leftMargin: FiliTheme.space2; right: chevron.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                text: row.modelData.name
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeList
                color: row.modelData.hidden && !row.sel ? FiliTheme.textSecondary : FiliTheme.text
            }
            Text {
                id: chevron
                anchors { right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                visible: row.modelData.isDir
                text: "›"
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.textSecondary
            }
            MouseArea {
                id: area
                anchors.fill: parent
                hoverEnabled: true
                onClicked: pane.picked(row.modelData.path, row.modelData.isDir)
            }
        }
    }
    FiliScrollBar {
        flick: list
        visible: needed
        anchors { top: list.top; bottom: list.bottom; right: list.right }
    }
    Rectangle {
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
        width: 1
        color: FiliTheme.divider
    }
}
