// Disk Usage: what fills a folder, as a map of rectangles sized by the space each item takes on the disk (a treemap).
// The scan stays on the file system of the folder (other mounts, /proc, network and cloud drives are not entered),
// does not follow links, counts the blocks really used (a sparse file counts for what it holds) and a hard-linked file
// once. Items are coloured by kind (videos, pictures, sound, documents, archives, code, the rest); a folder takes the
// kind that fills it most. Folders a program makes again by itself (caches, node_modules, Rust target, Python
// virtual environments...) are marked "can be regenerated": they are the first ones to clear.
use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Video,
    Picture,
    Audio,
    Document,
    Archive,
    Code,
    Other,
}

pub const KINDS: [Kind; 7] = [
    Kind::Video,
    Kind::Picture,
    Kind::Audio,
    Kind::Document,
    Kind::Archive,
    Kind::Code,
    Kind::Other,
];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Video => "video",
            Kind::Picture => "picture",
            Kind::Audio => "audio",
            Kind::Document => "document",
            Kind::Archive => "archive",
            Kind::Code => "code",
            Kind::Other => "other",
        }
    }
    fn index(self) -> usize {
        KINDS.iter().position(|k| *k == self).unwrap_or(6)
    }
}

/// Kind of a file from its name (extension)
pub fn kind_of(name: &str) -> Kind {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v" | "wmv" | "flv" | "mpg" | "mpeg"
        | "m2ts" | "3gp" | "ogv" => Kind::Video,
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "avif" | "heic" | "heif" | "jxl" | "tif"
        | "tiff" | "bmp" | "svg" | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "orf"
        | "rw2" | "psd" | "xcf" | "kra" | "ico" => Kind::Picture,
        "mp3" | "flac" | "ogg" | "opus" | "m4a" | "aac" | "wav" | "aiff" | "aif" | "wma"
        | "alac" | "ape" => Kind::Audio,
        "pdf" | "epub" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "xls" | "xlsx" | "ods"
        | "csv" | "ppt" | "pptx" | "odp" | "djvu" | "cbz" | "cbr" | "pages" | "numbers" | "key"
        | "tex" => Kind::Document,
        "zip" | "7z" | "rar" | "tar" | "gz" | "tgz" | "xz" | "txz" | "zst" | "bz2" | "lz"
        | "lzma" | "iso" | "img" | "dmg" | "xbps" | "deb" | "rpm" | "appimage" | "qcow2"
        | "vdi" | "vmdk" => Kind::Archive,
        "rs" | "c" | "h" | "cpp" | "hpp" | "cc" | "py" | "js" | "mjs" | "ts" | "tsx" | "jsx"
        | "go" | "rb" | "java" | "kt" | "swift" | "qml" | "sh" | "zsh" | "lua" | "toml"
        | "json" | "yaml" | "yml" | "html" | "css" | "scss" | "sql" | "php" | "ex" | "exs"
        | "erl" | "hs" | "ml" | "zig" | "nim" | "dart" | "vue" | "svelte" | "o" | "a" | "so"
        | "rlib" | "rmeta" | "pyc" | "class" | "jar" | "wasm" => Kind::Code,
        _ => Kind::Other,
    }
}

/// A folder that a program makes again by itself (clearing it loses no work): caches and build outputs, recognised
/// by their name and, for the ambiguous ones, by what lies next to them or inside
pub fn regenerable(dir: &Path, name: &str) -> bool {
    match name {
        ".cache" | "node_modules" | "__pycache__" | ".pytest_cache" | ".mypy_cache"
        | ".ruff_cache" | ".tox" | ".gradle" | ".next" | ".nuxt" | ".parcel-cache" | ".turbo"
        | ".zig-cache" | "zig-cache" | ".svelte-kit" | ".angular" => true,
        // Rust: target/ next to a Cargo.toml
        "target" => dir.parent().is_some_and(|p| p.join("Cargo.toml").is_file()),
        // Python virtual environment
        ".venv" | "venv" | "env" => dir.join("pyvenv.cfg").is_file(),
        // Thumbnails and caches of the desktop, browsers' caches
        "thumbnails" | "Cache" | "Code Cache" | "GPUCache" | "ShaderCache" | "GrShaderCache"
        | "CacheStorage" => dir.parent().is_some_and(|p| {
            p.ends_with(".cache")
                || p.components()
                    .any(|c| c.as_os_str() == ".cache" || c.as_os_str() == ".config")
        }),
        _ => false,
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub size: u64,
    pub files: u64,
    pub dir: bool,
    pub regen: bool,
    // Bytes of each kind (KINDS order) in the item
    pub kinds: [u64; 7],
    pub children: Vec<Node>,
}

impl Node {
    /// Kind that fills the item most
    pub fn kind(&self) -> Kind {
        let mut best = (0, 6);
        for (i, b) in self.kinds.iter().enumerate() {
            if *b > best.0 {
                best = (*b, i);
            }
        }
        KINDS[best.1]
    }
    /// The node at a relative path ("" = this one)
    pub fn find(&self, rel: &str) -> Option<&Node> {
        let mut n = self;
        for part in rel.split('/').filter(|p| !p.is_empty()) {
            n = n.children.iter().find(|c| c.name == part)?;
        }
        Some(n)
    }
    /// Removes the item at a relative path (moved to the trash) and takes its size off its parents; true if found
    pub fn remove(&mut self, rel: &str) -> bool {
        fn go(n: &mut Node, parts: &[&str]) -> Option<(u64, u64, [u64; 7])> {
            let (first, rest) = parts.split_first()?;
            let i = n.children.iter().position(|c| c.name == *first)?;
            let gone = if rest.is_empty() {
                let c = n.children.remove(i);
                (c.size, c.files, c.kinds)
            } else {
                go(&mut n.children[i], rest)?
            };
            n.size = n.size.saturating_sub(gone.0);
            n.files = n.files.saturating_sub(gone.1);
            for (k, b) in n.kinds.iter_mut().zip(gone.2) {
                *k = k.saturating_sub(b);
            }
            Some(gone)
        }
        let parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
        go(self, &parts).is_some()
    }
}

/// Progress of a scan, read by the window while it runs
#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub bytes: AtomicU64,
    // Cancelled (another scan, window closed), finished
    pub stop: AtomicBool,
    pub done: AtomicBool,
}

struct Ctx<'a> {
    dev: u64,
    seen: Mutex<HashSet<(u64, u64)>>,
    progress: &'a Progress,
}

fn file_node(name: String, meta: &fs::Metadata, ctx: &Ctx) -> Option<Node> {
    // A hard-linked file counts once
    if meta.nlink() > 1 && !ctx.seen.lock().unwrap().insert((meta.dev(), meta.ino())) {
        return None;
    }
    let size = meta.blocks() * 512;
    ctx.progress.files.fetch_add(1, Relaxed);
    ctx.progress.bytes.fetch_add(size, Relaxed);
    let mut kinds = [0; 7];
    kinds[kind_of(&name).index()] = size;
    Some(Node {
        name,
        size,
        files: 1,
        dir: false,
        regen: false,
        kinds,
        children: Vec::new(),
    })
}

fn scan_dir(path: &Path, name: String, ctx: &Ctx) -> Node {
    let regen = regenerable(path, &name);
    let mut node = Node {
        name,
        size: 0,
        files: 0,
        dir: true,
        regen,
        kinds: [0; 7],
        children: Vec::new(),
    };
    if let Ok(meta) = fs::symlink_metadata(path) {
        node.size = meta.blocks() * 512;
    }
    let Ok(rd) = fs::read_dir(path) else {
        return node;
    };
    for e in rd.flatten() {
        if ctx.progress.stop.load(Relaxed) {
            break;
        }
        let Ok(meta) = e.metadata() else { continue };
        let child_name = e.file_name().to_string_lossy().into_owned();
        let child = if meta.is_dir() {
            // Another file system (a mount): not entered
            if meta.dev() != ctx.dev {
                continue;
            }
            scan_dir(&e.path(), child_name, ctx)
        } else if meta.file_type().is_symlink() {
            continue;
        } else {
            match file_node(child_name, &meta, ctx) {
                Some(n) => n,
                None => continue,
            }
        };
        add(&mut node, child);
    }
    node
}

fn add(parent: &mut Node, child: Node) {
    parent.size += child.size;
    parent.files += child.files;
    for (k, b) in parent.kinds.iter_mut().zip(child.kinds) {
        *k += b;
    }
    parent.children.push(child);
}

/// Scans root; the first level is shared between a few threads (one subtree each), the rest is walked by the thread
/// that owns the subtree. Children are sorted biggest first.
pub fn scan(root: &Path, progress: &Progress) -> Node {
    let name = root
        .file_name()
        .map_or_else(|| "/".into(), |n| n.to_string_lossy().into_owned());
    let dev = fs::metadata(root).map_or(0, |m| m.dev());
    let ctx = Ctx {
        dev,
        seen: Mutex::new(HashSet::new()),
        progress,
    };
    let mut node = Node {
        name,
        size: 0,
        files: 0,
        dir: true,
        regen: false,
        kinds: [0; 7],
        children: Vec::new(),
    };
    let entries: Vec<fs::DirEntry> = fs::read_dir(root)
        .map(|rd| rd.flatten().collect())
        .unwrap_or_default();
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 6));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    let Some(e) = entries.get(i) else { break };
                    if progress.stop.load(Relaxed) {
                        break;
                    }
                    let Ok(meta) = e.metadata() else { continue };
                    let n = e.file_name().to_string_lossy().into_owned();
                    let child = if meta.is_dir() {
                        if meta.dev() != dev {
                            continue;
                        }
                        Some(scan_dir(&e.path(), n, &ctx))
                    } else if meta.file_type().is_symlink() {
                        None
                    } else {
                        file_node(n, &meta, &ctx)
                    };
                    if let Some(c) = child {
                        results.lock().unwrap().push(c);
                    }
                }
            });
        }
    });
    for c in results.into_inner().unwrap() {
        add(&mut node, c);
    }
    sort(&mut node);
    node
}

fn sort(n: &mut Node) {
    n.children
        .sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    for c in &mut n.children {
        sort(c);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Squarified treemap (Bruls, Huizing, van Wijk): sizes sorted biggest first, laid out in rows along the short side so
/// that the rectangles stay close to squares. Returns one rectangle per size, in the same order.
// geometry of the treemap (x, y, w, h)
#[allow(clippy::many_single_char_names)]
pub fn squarify(sizes: &[f64], area: Rect) -> Vec<Rect> {
    let mut out = Vec::with_capacity(sizes.len());
    let total: f64 = sizes.iter().sum();
    if total <= 0.0 || area.w <= 0.0 || area.h <= 0.0 {
        return sizes
            .iter()
            .map(|_| Rect {
                x: area.x,
                y: area.y,
                w: 0.0,
                h: 0.0,
            })
            .collect();
    }
    // Areas in pixels
    let scale = area.w * area.h / total;
    let areas: Vec<f64> = sizes.iter().map(|s| s * scale).collect();
    let mut free = area;
    let mut i = 0;
    while i < areas.len() {
        let side = free.w.min(free.h);
        // Grow the row while the worst aspect ratio improves
        let mut j = i + 1;
        let worst = |row: &[f64]| -> f64 {
            let sum: f64 = row.iter().sum();
            let (mx, mn) = row
                .iter()
                .fold((0.0f64, f64::MAX), |(a, b), &r| (a.max(r), b.min(r)));
            if sum <= 0.0 || mn <= 0.0 {
                return f64::MAX;
            }
            let s2 = side * side;
            (s2 * mx / (sum * sum)).max(sum * sum / (s2 * mn))
        };
        while j < areas.len() && worst(&areas[i..=j]) <= worst(&areas[i..j]) {
            j += 1;
        }
        let row = &areas[i..j];
        let sum: f64 = row.iter().sum();
        if free.w >= free.h {
            // Column on the left, as wide as the row needs
            let w = if free.h > 0.0 { sum / free.h } else { 0.0 };
            let mut y = free.y;
            for a in row {
                let h = if w > 0.0 { a / w } else { 0.0 };
                out.push(Rect { x: free.x, y, w, h });
                y += h;
            }
            free = Rect {
                x: free.x + w,
                y: free.y,
                w: (free.w - w).max(0.0),
                h: free.h,
            };
        } else {
            let h = if free.w > 0.0 { sum / free.w } else { 0.0 };
            let mut x = free.x;
            for a in row {
                let w = if h > 0.0 { a / h } else { 0.0 };
                out.push(Rect { x, y: free.y, w, h });
                x += w;
            }
            free = Rect {
                x: free.x,
                y: free.y + h,
                w: free.w,
                h: (free.h - h).max(0.0),
            };
        }
        i = j;
    }
    out
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", u32::from(c));
            }
            c => o.push(c),
        }
    }
    o
}

/// The items of one level as JSON, laid out in w x h: the biggest ones (at most `max`, and none under 0.1 % of the
/// level), the rest gathered in one "smaller items" tile. Each item: name, path (relative to the scan root), size,
/// size text, files, dir, regen, kind, x, y, w, h.
// sizes shown as proportions: float precision is plenty
#[allow(clippy::cast_precision_loss)]
pub fn level_json(
    root: &Node,
    rel: &str,
    w: f64,
    h: f64,
    max: usize,
    size_text: impl Fn(u64) -> String,
) -> String {
    let Some(node) = root.find(rel) else {
        return "[]".into();
    };
    let floor = node.size / 1000;
    let mut shown: Vec<&Node> = node
        .children
        .iter()
        .filter(|c| c.size > 0 && c.size >= floor)
        .take(max)
        .collect();
    let rest: Vec<&Node> = node
        .children
        .iter()
        .filter(|c| c.size > 0)
        .skip(shown.len())
        .collect();
    let rest_size: u64 = rest.iter().map(|c| c.size).sum();
    if shown.is_empty() && rest.is_empty() {
        return "[]".into();
    }
    let mut sizes: Vec<f64> = shown.iter().map(|c| c.size as f64).collect();
    if rest_size > 0 {
        sizes.push(rest_size as f64);
    }
    // The smaller items tile sits in the order of its size
    let rects = squarify(
        &sizes,
        Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
        },
    );
    let base = rel.trim_matches('/');
    let mut out = String::from("[");
    for (i, c) in shown.drain(..).enumerate() {
        let r = rects[i];
        let path = if base.is_empty() {
            c.name.clone()
        } else {
            format!("{base}/{}", c.name)
        };
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"name\":\"{}\",\"path\":\"{}\",\"size\":{},\"sizeText\":\"{}\",\"files\":{},\"dir\":{},\"regen\":{},\"kind\":\"{}\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1}}}",
            esc(&c.name),
            esc(&path),
            c.size,
            esc(&size_text(c.size)),
            c.files,
            c.dir,
            c.regen,
            c.kind().name(),
            r.x,
            r.y,
            r.w,
            r.h
        );
    }
    if rest_size > 0 {
        let r = rects[rects.len() - 1];
        let files: u64 = rest.iter().map(|c| c.files).sum();
        if out.len() > 1 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"name\":\"\",\"rest\":{},\"path\":\"\",\"size\":{},\"sizeText\":\"{}\",\"files\":{},\"dir\":false,\"regen\":false,\"kind\":\"other\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1}}}",
            rest.len(),
            rest_size,
            esc(&size_text(rest_size)),
            files,
            r.x,
            r.y,
            r.w,
            r.h
        );
    }
    out.push(']');
    out
}

/// Space that can be regenerated under a node (biggest regenerable folders first, not nested in one another)
pub fn regenerable_total(n: &Node) -> u64 {
    if n.regen {
        return n.size;
    }
    n.children.iter().map(regenerable_total).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(name: &str, size: u64) -> Node {
        let mut kinds = [0; 7];
        kinds[kind_of(name).index()] = size;
        Node {
            name: name.into(),
            size,
            files: 1,
            dir: false,
            regen: false,
            kinds,
            children: vec![],
        }
    }

    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind_of("Film.MKV"), Kind::Video);
        assert_eq!(kind_of("a.tar.zst"), Kind::Archive);
        assert_eq!(kind_of("IMG_001.HEIC"), Kind::Picture);
        assert_eq!(kind_of("main.rs"), Kind::Code);
        assert_eq!(kind_of("Makefile"), Kind::Other);
    }

    #[test]
    fn squarify_fills_the_area_without_overlap() {
        let sizes = [6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0];
        let area = Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        };
        let r = squarify(&sizes, area);
        assert_eq!(r.len(), sizes.len());
        let total: f64 = r.iter().map(|r| r.w * r.h).sum();
        assert!((total - 240_000.0).abs() < 1.0, "{total}");
        for (i, a) in r.iter().enumerate() {
            // Each area follows its size
            assert!((a.w * a.h - sizes[i] / 24.0 * 240_000.0).abs() < 1.0);
            assert!(a.x >= -0.01 && a.y >= -0.01 && a.x + a.w <= 600.01 && a.y + a.h <= 400.01);
            for b in &r[i + 1..] {
                let ox = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
                let oy = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
                assert!(ox <= 0.01 || oy <= 0.01, "{a:?} {b:?}");
            }
        }
        // Close to squares: no sliver for these sizes
        assert!(r.iter().all(|r| r.w.max(r.h) / r.w.min(r.h) < 4.0), "{r:?}");
    }

    #[test]
    fn scan_counts_blocks_kinds_and_regenerable_folders() {
        let root = std::env::temp_dir().join(format!("fili-usage-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("proj/target/debug")).unwrap();
        fs::create_dir_all(root.join("photos")).unwrap();
        fs::write(root.join("proj/Cargo.toml"), "[package]\n").unwrap();
        fs::write(root.join("proj/target/debug/app"), vec![1u8; 200_000]).unwrap();
        fs::write(root.join("photos/a.jpg"), vec![1u8; 100_000]).unwrap();
        fs::hard_link(root.join("photos/a.jpg"), root.join("photos/b.jpg")).unwrap();
        std::os::unix::fs::symlink("/usr", root.join("link")).unwrap();
        let p = Progress::default();
        let n = scan(&root, &p);
        let photos = n.find("photos").unwrap();
        // The hard link counts once
        assert_eq!(photos.files, 1);
        assert_eq!(photos.kind(), Kind::Picture);
        assert!(n.find("proj/target").unwrap().regen);
        assert!(!n.find("proj").unwrap().regen);
        assert!(n.find("link").is_none());
        assert_eq!(n.children[0].name, "proj");
        assert!(regenerable_total(&n) >= 200_000);
        let mut m = n.clone();
        let before = m.size;
        let gone = m.find("proj/target").unwrap().size;
        assert!(m.remove("proj/target"));
        assert_eq!(m.size, before - gone);
        assert!(m.find("proj/target").is_none());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn level_gathers_the_small_items() {
        let mut root = Node {
            name: "r".into(),
            size: 0,
            files: 0,
            dir: true,
            regen: false,
            kinds: [0; 7],
            children: vec![],
        };
        for (n, s) in [
            ("big.mkv", 900_000u64),
            ("mid.pdf", 90_000),
            ("a.txt", 400),
            ("b.txt", 300),
        ] {
            add(&mut root, leaf(n, s));
        }
        sort(&mut root);
        let j = level_json(&root, "", 100.0, 100.0, 2, |s| format!("{s} B"));
        let v: Vec<&str> = j.split("},{").collect();
        assert_eq!(v.len(), 3, "{j}");
        assert!(
            j.contains("\"name\":\"big.mkv\"")
                && j.contains("\"kind\":\"video\"")
                && j.contains("\"rest\":2"),
            "{j}"
        );
        assert_eq!(
            level_json(&root, "nope", 10.0, 10.0, 5, |s| s.to_string()),
            "[]"
        );
    }
}
