// A click elsewhere while renaming in place, on the real qml/FileList.qml (copied next to this file by tests/rename-click.sh)
// with stand-ins for the Rust objects. Headless: QT_QPA_PLATFORM=offscreen.
import QtQuick
import QtTest
import Fili.Files
import Fili.UI

Item {
    width: 600; height: 400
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
    FolderModel { id: folder }
    FileList { id: files; anchors.fill: parent; folder: folder }
    TestCase {
        name: "rename-click"
        when: windowShown
        function init() {
            folder.clear();
            ["a", "b", "c"].forEach((n, i) => folder.add(n, i));
            files.renaming = -1;
            files.selected = ({});
        }
        function rowItem(i) {
            const list = files.active;
            list.forceLayout();
            return list.itemAtIndex(i);
        }
        // Renames row 0 to "z" (it moves to the end), then clicks the right end of row `clicked`, outside the field
        function renameThenClick(clicked) {
            failOnWarning(/ReferenceError|TypeError/);
            files.select(0);
            files.startRename();
            const editor = findChild(rowItem(0), "renameInput");
            verify(editor, "rename field");
            tryVerify(() => editor.activeFocus);
            editor.text = "z";
            const row = rowItem(clicked);
            mouseClick(row, row.width - 4, row.height / 2);
            wait(50);
            compare(files.renaming, -1);
            compare(folder.pathAt(2), "/d/z");
        }
        // Search results in use are held in place (FolderModel.hold): by a selection, or a pointer that moves
        function test_selection_and_pointer_hold_the_results() {
            mouseMove(files, 5, files.height - 5);
            folder.held = 0;
            mouseMove(files, 40, files.height - 40);
            verify(folder.held > 0, "pointer moved");
            folder.held = 0;
            files.select(1);
            verify(folder.held > 0, "row selected");
        }
        function test_click_on_the_renamed_row() {
            renameThenClick(0);
            compare(Object.keys(files.selected).join(","), "/d/z");
        }
        function test_click_on_another_row() {
            renameThenClick(1);
            compare(Object.keys(files.selected).join(","), "/d/b");
        }
    }
}
