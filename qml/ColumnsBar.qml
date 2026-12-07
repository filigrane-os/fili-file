// Horizontal scroll bar of the column view, along the whole width of the columns (like the Finder's): its handle is the
// share of the columns on screen (the parents scrolled by the strip, plus the two columns that always stay visible).
// Drag the handle or click in the track (one column) to go back through the parents.
import QtQuick
import Fili.UI

Item {
    id: bar
    required property Flickable flick
    // Width of one column, and the room the strip leaves to the folder shown and the selected folder
    property real step: 240
    readonly property real total: flick.contentWidth + (width - flick.width)
    readonly property real thumbWidth: Math.max(32, Math.min(width, width * width / Math.max(1, total)))
    readonly property real span: flick.contentWidth - flick.width
    readonly property real fraction: span > 0 ? Math.max(0, Math.min(1, flick.contentX / span)) : 0
    visible: span > 1
    height: visible ? 14 : 0
    z: 50

    Rectangle {
        id: thumb
        y: (parent.height - height) / 2
        x: bar.fraction * (bar.width - width)
        width: bar.thumbWidth
        height: grip.containsMouse || grip.pressed ? 8 : 6
        radius: height / 2
        color: FiliTheme.alpha(FiliTheme.text, grip.pressed ? 0.55 : grip.containsMouse ? 0.45 : 0.3)
    }
    // Click in the track: one column towards the click
    MouseArea {
        anchors.fill: parent
        onClicked: e => {
            const to = e.x < thumb.x ? bar.flick.contentX - bar.step : bar.flick.contentX + bar.step;
            bar.flick.contentX = Math.max(0, Math.min(bar.span, to));
        }
    }
    MouseArea {
        id: grip
        x: thumb.x
        width: thumb.width
        height: parent.height
        hoverEnabled: true
        property real startX: 0
        property real startContent: 0
        onPressed: e => {
            startX = mapToItem(bar, e.x, 0).x;
            startContent = bar.flick.contentX;
        }
        onPositionChanged: e => {
            if (!pressed)
                return;
            const room = bar.width - bar.thumbWidth;
            const dx = mapToItem(bar, e.x, 0).x - startX;
            if (room > 0)
                bar.flick.contentX = Math.max(0, Math.min(bar.span, startContent + dx / room * bar.span));
        }
    }
}
