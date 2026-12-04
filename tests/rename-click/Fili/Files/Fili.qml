pragma Singleton
import QtQuick
// Stand-in for the Rust object: what qml/FileList.qml asks of it
QtObject {
    property bool keyNav: false
    property bool light: false
    property string accent: "default"
    function tr(s) { return s; }
    function viewMode() { return "list"; }
    function setViewMode(m) {}
    function columns() { return "size"; }
    function setColumns(c) {}
    function uiState(k) { return ""; }
    function setUiState(k, v) {}
    function tint(icon, accent, light) { return ""; }
}
