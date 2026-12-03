// Drag of the favorites with the mouse, on the real qml/Sidebar.qml (copied next to this file by tests/sidebar-drag.sh)
// with a stand-in for the Rust object (Fili/Files/Fili.qml). Headless: QT_QPA_PLATFORM=offscreen.
import QtQuick
import QtTest
import Fili.Files
import Fili.UI

Item {
    width: 300; height: 500
    readonly property bool kitReady: { FiliHost.backend = backend; return true; }
    QtObject {
        id: backend
        property bool light: false
        property string accent: "default"
        property int settingsRev: 0
        property bool keyNav: false
        function themeJson() {
            const x = new XMLHttpRequest();
            x.open("GET", Qt.resolvedUrl("theme.json"), false);
            x.send();
            return x.responseText;
        }
    }
    Sidebar { id: side; anchors.fill: parent }
    TestCase {
        name: "sidebar"
        when: windowShown
        // The row of places[i]: the kit's rows of the sidebar carry that index (`at`)
        function findRow(o, i) {
            if (o.at === i && o.visible)
                return o;
            for (let k = 0; k < o.children.length; ++k) {
                const r = findRow(o.children[k], i);
                if (r)
                    return r;
            }
            return null;
        }
        function rowCenter(i) {
            wait(20);
            const it = findRow(side, i);
            return it.mapToItem(side, it.width / 2, it.height / 2);
        }
        function test_drag_down_reorders() {
            compare(Fili.favs.join(","), "/a,/b,/c,/d");
            // places 0..3 are the favorites, place 4 is in Locations
            const a = rowCenter(0), c = rowCenter(2);
            mousePress(side, a.x, a.y);
            mouseMove(side, a.x, a.y + 10);
            mouseMove(side, c.x, c.y);
            verify(side.dragFrom === 0, "drag started on row 0, dragFrom=" + side.dragFrom);
            compare(side.dragTo, 2);
            // What is picked up follows the pointer
            compare(side.dragName, "a");
            verify(Math.abs(side.dragY - c.y) < 2, "the dragged row is drawn at the pointer, dragY=" + side.dragY + " pointer=" + c.y);
            mouseRelease(side, c.x, c.y);
            compare(Fili.favs.join(","), "/b,/c,/a,/d");
            compare(side.dragFrom, -1);
            compare(side.cursor, 2, "the cursor follows the moved favorite");
        }
        function test_a_click_is_not_a_drag() {
            Fili.calls = [];
            const b = rowCenter(1);
            const opened = [];
            side.open.connect(p => opened.push(p));
            mouseClick(side, b.x, b.y);
            compare(opened.length, 1, "a plain click still opens the place");
            compare(Fili.calls.length, 0);
        }
        function test_the_release_of_a_drag_does_not_open_the_place() {
            const opened = [];
            side.open.connect(p => opened.push(p));
            const x = rowCenter(3);
            mousePress(side, x.x, x.y);
            mouseMove(side, x.x, x.y - 12);
            mouseMove(side, x.x, rowCenter(1).y);
            mouseRelease(side, x.x, rowCenter(1).y);
            compare(opened.length, 0, "no navigation after a drag");
        }
        function test_a_second_drag_after_a_move() {
            const before = Fili.favs.slice();
            for (let n = 0; n < 2; ++n) {
                const a = rowCenter(0), b = rowCenter(1);
                mousePress(side, a.x, a.y);
                mouseMove(side, a.x, a.y + 10);
                mouseMove(side, b.x, b.y);
                compare(side.dragTo, 1, "drag " + n);
                mouseRelease(side, b.x, b.y);
                wait(50);
            }
            compare(Fili.favs.join(","), before.join(","));
        }
        function test_it_stays_inside_the_section() {
            const a = rowCenter(1);
            const computer = rowCenter(4);
            mousePress(side, a.x, a.y);
            mouseMove(side, a.x, a.y + 10);
            mouseMove(side, computer.x, computer.y);
            verify(side.dragTo <= 3, "never past the last favorite, dragTo=" + side.dragTo);
            mouseRelease(side, computer.x, computer.y);
            compare(Fili.favs[Fili.favs.length - 1], Fili.favs[3]);
        }
    }
}
