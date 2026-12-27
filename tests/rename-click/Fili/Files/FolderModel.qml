import QtQuick
// Stand-in for the folder model: a rename takes the row out and puts it back at its sorted place, as the real one does
ListModel {
    id: m
    property string path: "/d"
    property int sortKey: 0
    property bool sortDesc: false
    property bool indexing: false
    property string filter: ""
    signal thumbReady(string path)
    signal scrubReady(string path, string dir, int count, int total)
    function add(name, at) {
        m.insert(at, { name: name, path: "/d/" + name, isDir: false, icon: "", hidden: false, thumb: "", thumbReady: false, isImage: false, isVideo: false, size: "1 B" });
    }
    function pathAt(i) { return i >= 0 && i < m.count ? m.get(i).path : ""; }
    function rowOf(name) { for (let i = 0; i < m.count; ++i) if (m.get(i).name === name) return i; return -1; }
    function has(p) { return rowOf(p.split("/").pop()) >= 0; }
    function describe(s) { return ""; }
    function find(s) { return -1; }
    property int held: 0
    function hold() { held++; }
    function scrub(p) {}
    function scrubStop() {}
    function sortBy(c, i) { return i; }
    function uris(s) { return ""; }
    function rename(path, name) {
        const i = rowOf(path.split("/").pop());
        m.remove(i);
        let at = 0;
        while (at < m.count && m.get(at).name < name) ++at;
        add(name, at);
        return at;
    }
}
