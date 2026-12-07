// The parents of the folder shown, as columns (root first), each with the item that leads to the next column selected.
// It scrolls sideways and stays on its last column. The folder shown comes after it (the FileList).
import QtQuick
import Fili.Files
import Fili.UI

Item {
    id: strip
    required property string path
    property bool showHidden: false
    property int sortKey: 0
    property bool sortDesc: false
    property int rev: 0
    property int paneWidth: 220
    signal picked(string path, bool isDir)

    // "/a/b/c" -> ["/", "/a", "/a/b"]: the folders above the one shown
    readonly property var parents: {
        const out = [];
        const parts = strip.path.split("/").filter(p => p !== "");
        let acc = "";
        out.push("/");
        for (let i = 0; i < parts.length - 1; i++) {
            acc += "/" + parts[i];
            out.push(acc);
        }
        return parts.length === 0 ? [] : out;
    }
    clip: true
    readonly property alias flick: flick
    function toEnd() {
        flick.contentX = Math.max(0, flick.contentWidth - flick.width);
    }
    onParentsChanged: Qt.callLater(toEnd)
    onWidthChanged: Qt.callLater(toEnd)

    Flickable {
        id: flick
        anchors.fill: parent
        // Two more columns after the parents: the folder shown and the selected one (placed by the window)
        contentWidth: row.width + 2 * strip.paneWidth
        contentHeight: height
        flickableDirection: Flickable.HorizontalFlick
        onContentWidthChanged: Qt.callLater(strip.toEnd)
        boundsBehavior: Flickable.StopAtBounds
        Row {
            id: row
            height: flick.height
            Repeater {
                model: strip.parents
                delegate: ColumnPane {
                    required property string modelData
                    required property int index
                    width: strip.paneWidth
                    height: row.height
                    folderPath: modelData
                    // The next column's folder (the folder shown for the last parent)
                    current: index + 1 < strip.parents.length ? strip.parents[index + 1] : strip.path
                    showHidden: strip.showHidden
                    sortKey: strip.sortKey
                    sortDesc: strip.sortDesc
                    rev: strip.rev
                    onPicked: (p, d) => strip.picked(p, d)
                }
            }
        }
    }
}
