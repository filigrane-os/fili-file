// Reading of a folder, sorting and formatting of the columns (size, date). Without Qt: tested by cargo test.
use crate::i18n::{num, tr, trf};
use std::{
    cmp::Ordering,
    fs, io,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub mtime: i64,
    pub exec: bool,
    // Creation (birth date of the file, else the modification), permissions (rwxr-xr-x), owner, readable type
    pub created: i64,
    pub mode: u32,
    pub uid: u32,
    pub kind: String,
}

impl Entry {
    pub fn hidden(&self) -> bool {
        self.name.starts_with('.')
    }
}

pub fn entry(path: &Path) -> Option<Entry> {
    // A link takes the type of its target (link to a folder = folder); broken link: the link itself
    let m = fs::metadata(path)
        .or_else(|_| fs::symlink_metadata(path))
        .ok()?;
    Some(build(path, &m))
}

fn build(path: &Path, m: &fs::Metadata) -> Entry {
    let name = path
        .file_name()
        .map_or("/".into(), |n| n.to_string_lossy().into_owned());
    Entry {
        path: path.to_string_lossy().into_owned(),
        is_dir: m.is_dir(),
        size: m.len(),
        mtime: m.mtime(),
        exec: m.is_file() && m.permissions().mode() & 0o111 != 0,
        created: m
            .created()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(m.mtime(), |d| d.as_secs() as i64),
        mode: m.permissions().mode() & 0o777,
        uid: m.uid(),
        kind: crate::icons::kind(&name, m.is_dir()),
        name,
    }
}

// Reading of a folder: the metadata come from the folder descriptor (faster than a stat per full
// path); only links go through the resolution of their target
fn list_one(dir: &Path) -> io::Result<Vec<Entry>> {
    Ok(fs::read_dir(dir)?
        .filter_map(|e| {
            let e = e.ok()?;
            let path = e.path();
            match e.metadata() {
                Ok(m) if !m.file_type().is_symlink() => Some(build(&path, &m)),
                _ => entry(&path),
            }
        })
        .collect())
}

// The Trash gathers the one of the home folder and the ones of the other mounted volumes (.Trash-UID of a USB stick, of /tmp...)
pub fn list(dir: &Path) -> io::Result<Vec<Entry>> {
    let mut all = list_one(dir)?;
    if dir == crate::ops::trash_files() {
        for base in crate::ops::volume_trashes() {
            all.extend(list_one(&base.join("files")).unwrap_or_default());
        }
    }
    Ok(all)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Name,
    Size,
    Date,
    Kind,
    Created,
    Permissions,
    Owner,
}

impl Key {
    pub fn from(i: i32) -> Key {
        match i {
            1 => Key::Size,
            2 => Key::Date,
            3 => Key::Kind,
            4 => Key::Created,
            5 => Key::Permissions,
            6 => Key::Owner,
            _ => Key::Name,
        }
    }
}

// Global sort on the chosen column: folders and files mixed. The size of a folder is not shown: it counts as 0.
pub fn sort(v: &mut [Entry], key: Key, desc: bool) {
    let size = |e: &Entry| if e.is_dir { 0 } else { e.size };
    v.sort_by(|a, b| {
        let o = match key {
            Key::Size => size(a).cmp(&size(b)),
            Key::Date => a.mtime.cmp(&b.mtime),
            Key::Kind => natural(&a.kind, &b.kind),
            Key::Created => a.created.cmp(&b.created),
            Key::Permissions => a.mode.cmp(&b.mode),
            Key::Owner => natural(&owner(a.uid), &owner(b.uid)),
            _ => Ordering::Equal,
        }
        .then_with(|| natural(&a.name, &b.name));
        if desc { o.reverse() } else { o }
    });
}

// Name of the owner (passwd), kept in memory; otherwise the number
pub fn owner(uid: u32) -> String {
    static CACHE: std::sync::Mutex<Vec<(u32, String)>> = std::sync::Mutex::new(Vec::new());
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, n)) = cache.iter().find(|(u, _)| *u == uid) {
        return n.clone();
    }
    let p = unsafe { libc::getpwuid(uid) };
    let name = if p.is_null() {
        uid.to_string()
    } else {
        unsafe { std::ffi::CStr::from_ptr((*p).pw_name) }
            .to_string_lossy()
            .into_owned()
    };
    cache.push((uid, name.clone()));
    name
}

// Permissions in the style of ls: rwxr-xr-x
pub fn permissions(mode: u32) -> String {
    "rwxrwxrwx"
        .chars()
        .enumerate()
        .map(|(i, c)| if mode & (0o400 >> i) != 0 { c } else { '-' })
        .collect()
}

// Natural order: ignoring case and accents, numbers compared by value ("photo 2" before "photo 10")
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let (n, m) = (digits(&mut x), digits(&mut y));
                let (n, m) = (n.trim_start_matches('0'), m.trim_start_matches('0'));
                let o = n.len().cmp(&m.len()).then_with(|| n.cmp(m));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = fold(c).cmp(&fold(d));
                if o != Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

// The name starts with prefix, ignoring case and accents (keyboard input in the list)
pub fn starts_with(name: &str, prefix: &str) -> bool {
    let mut n = name.chars().map(fold);
    prefix.chars().map(fold).all(|c| n.next() == Some(c))
}

// Selection pattern: "*" (sequence of characters) and "?" (one character), ignoring case; without wildcard, the name must contain the pattern
pub fn glob_match(name: &str, pattern: &str) -> bool {
    let n: Vec<char> = name.to_lowercase().chars().collect();
    let p: Vec<char> = pattern.trim().to_lowercase().chars().collect();
    if p.is_empty() {
        return false;
    }
    if !p.iter().any(|c| matches!(c, '*' | '?')) {
        return name.to_lowercase().contains(&p.iter().collect::<String>());
    }
    // Backtrack on the last "*"
    let (mut i, mut j, mut star, mut mark) = (0, 0, None, 0);
    while i < n.len() {
        if j < p.len() && (p[j] == '?' || p[j] == n[i]) {
            i += 1;
            j += 1;
        } else if j < p.len() && p[j] == '*' {
            star = Some(j);
            mark = i;
            j += 1;
        } else if let Some(s) = star {
            j = s + 1;
            mark += 1;
            i = mark;
        } else {
            return false;
        }
    }
    p[j..].iter().all(|&c| c == '*')
}

#[cfg(test)]
// The name contains needle, ignoring case and accents (folder filter)
pub fn contains(name: &str, needle: &str) -> bool {
    let n: String = name.chars().map(fold).collect();
    n.contains(&needle.chars().map(fold).collect::<String>())
}

// Fuzzy search in the style of fzf: each word of needle (separated by spaces) must appear in order in the
// path, ignoring case and accents. Higher score = better (consecutive letters, word starts, file name).
pub fn fuzzy(path: &str, needle: &str) -> Option<i64> {
    let hay: Vec<char> = path.chars().map(fold).collect();
    let base = hay.iter().rposition(|&c| c == '/').map_or(0, |i| i + 1);
    let mut total = 0;
    let mut any = false;
    for word in needle.split_whitespace() {
        any = true;
        let w: Vec<char> = word.chars().map(fold).collect();
        // End of the shortest forward match, then the tightest start walking backwards
        let mut j = 0;
        let mut end = 0;
        for (i, &c) in hay.iter().enumerate() {
            if c == w[j] {
                j += 1;
                if j == w.len() {
                    end = i;
                    break;
                }
            }
        }
        if j < w.len() {
            return None;
        }
        let mut pos = vec![0; w.len()];
        let mut k = w.len();
        let mut i = end + 1;
        while k > 0 {
            i -= 1;
            if hay[i] == w[k - 1] {
                k -= 1;
                pos[k] = i;
            }
        }
        let mut score = 0i64;
        for (n, &i) in pos.iter().enumerate() {
            score += 16;
            let prev = if i == 0 { '/' } else { hay[i - 1] };
            if matches!(prev, '/' | '-' | '_' | '.' | ' ') {
                score += 10;
            }
            if i == base {
                score += 10;
            }
            if n > 0 {
                score -= (i - pos[n - 1] - 1) as i64;
                if i == pos[n - 1] + 1 {
                    score += 8;
                }
            }
        }
        if pos[0] >= base {
            score += 30;
        }
        total += score;
    }
    // Short paths first on a tie
    any.then_some(total * 4 - (hay.len() - base) as i64)
}

// Mount points that make a recursive walk crawl: network file systems and FUSE (cloud drives such as rclone,
// sshfs, gvfs). Read from the text of /proc/self/mountinfo ("... mount point ... - fstype source options").
pub fn slow_mounts(mountinfo: &str) -> Vec<PathBuf> {
    mountinfo
        .lines()
        .filter_map(|l| {
            let (left, right) = l.split_once(" - ")?;
            let fstype = right.split(' ').next()?;
            let slow = fstype.starts_with("fuse.")
                || matches!(fstype, "nfs" | "nfs4" | "cifs" | "smb3" | "9p" | "davfs");
            if !slow {
                return None;
            }
            Some(crate::ops::mount_unescape(left.split(' ').nth(4)?))
        })
        .collect()
}

// Folders a search does not descend into (their own entry is still listed): version control, dependency and
// build trees, caches. Never applied to the folder the search starts in.
fn skipped_dir(name: &str, parent: &Path) -> bool {
    match name {
        ".git" | "node_modules" | "__pycache__" | ".cache" | ".venv" | ".npm" | ".rustup" => true,
        "target" => parent.join("Cargo.toml").exists(),
        _ => false,
    }
}

// The whole content of root, level by level (links to folders are not followed), without reading the
// metadata (name = relative path, the rest is filled in for the displayed results only). Hidden folders are
// only walked if hidden; slow mounts (network, cloud drives) below root are listed but not entered, unless the
// search starts inside one. emit receives the items in batches; stops at cap items or when emit returns false.
// metadata: the size and the date of change are read too (a search filtering on them), else left at zero
pub fn walk(
    root: &Path,
    hidden: bool,
    metadata: bool,
    cap: usize,
    emit: impl FnMut(Vec<Entry>) -> bool + Send,
) {
    let mounts = slow_mounts(&fs::read_to_string("/proc/self/mountinfo").unwrap_or_default());
    walk_with(root, hidden, metadata, cap, &mounts, emit);
}

pub fn walk_with(
    root: &Path,
    hidden: bool,
    metadata: bool,
    cap: usize,
    mounts: &[PathBuf],
    emit: impl FnMut(Vec<Entry>) -> bool + Send,
) {
    use std::sync::{
        Condvar, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
    };
    use std::time::{Duration, Instant};
    // Slow mounts the search does not enter: the ones strictly below root. Inside a slow mount, the user asked
    // for it: walk it, gently (two readers instead of one per core).
    let skip: Vec<&PathBuf> = mounts
        .iter()
        .filter(|m| m.starts_with(root) && m.as_path() != root)
        .collect();
    let root_slow = mounts.iter().any(|m| root.starts_with(m));
    let threads = if root_slow {
        2
    } else {
        std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 6))
    };

    struct Shared {
        queue: std::collections::VecDeque<PathBuf>,
        busy: usize,
    }
    let shared = Mutex::new(Shared {
        queue: std::collections::VecDeque::from([PathBuf::new()]),
        busy: 0,
    });
    let wake = Condvar::new();
    let emit = Mutex::new(emit);
    let total = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);

    let flush = |batch: &mut Vec<Entry>| {
        if !batch.is_empty() && !(emit.lock().unwrap())(std::mem::take(batch)) {
            stop.store(true, SeqCst);
            wake.notify_all();
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut batch: Vec<Entry> = Vec::new();
                let mut last = Instant::now();
                loop {
                    // Next folder; the walk is over when the queue is empty and no reader can add to it
                    let rel = {
                        let mut s = shared.lock().unwrap();
                        loop {
                            if stop.load(SeqCst) {
                                break None;
                            }
                            if let Some(r) = s.queue.pop_front() {
                                s.busy += 1;
                                break Some(r);
                            }
                            if s.busy == 0 {
                                wake.notify_all();
                                break None;
                            }
                            s = wake.wait(s).unwrap();
                        }
                    };
                    let Some(rel) = rel else { break };
                    let dir = root.join(&rel);
                    let mut subs = Vec::new();
                    if let Ok(rd) = fs::read_dir(&dir) {
                        for d in rd.flatten() {
                            let name = d.file_name().to_string_lossy().into_owned();
                            let sub = rel.join(&name);
                            let full = root.join(&sub);
                            let is_dir = d.file_type().is_ok_and(|t| t.is_dir());
                            if is_dir
                                && (hidden || !name.starts_with('.'))
                                && !skipped_dir(&name, &dir)
                                && !skip.iter().any(|m| m.as_path() == full)
                            {
                                subs.push(sub.clone());
                            }
                            let meta = if metadata { d.metadata().ok() } else { None };
                            batch.push(Entry {
                                path: full.to_string_lossy().into_owned(),
                                name: sub.to_string_lossy().into_owned(),
                                is_dir,
                                size: meta.as_ref().map_or(0, |m| m.len()),
                                mtime: meta.as_ref().map_or(0, |m| m.mtime()),
                                exec: false,
                                created: 0,
                                mode: 0,
                                uid: 0,
                                kind: String::new(),
                            });
                        }
                    }
                    let n = total.fetch_add(batch.len(), SeqCst) + batch.len();
                    // The first results show quickly, then bigger batches
                    if batch.len() >= 3000
                        || (!batch.is_empty() && last.elapsed() > Duration::from_millis(60))
                    {
                        flush(&mut batch);
                        last = Instant::now();
                    }
                    let mut s = shared.lock().unwrap();
                    s.busy -= 1;
                    if n >= cap {
                        stop.store(true, SeqCst);
                    } else {
                        s.queue.extend(subs);
                    }
                    wake.notify_all();
                }
                flush(&mut batch);
            });
        }
    });
}

fn digits(it: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut s = String::new();
    while let Some(c) = it.next_if(char::is_ascii_digit) {
        s.push(c);
    }
    s
}

pub(crate) fn fold(c: char) -> char {
    match c.to_lowercase().next().unwrap_or(c) {
        'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'ç' => 'c',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ÿ' => 'y',
        l => l,
    }
}

// Sizes in binary units, like the fili-shell (GiB, MiB)
pub fn size(n: u64) -> String {
    const UNITS: [&str; 4] = ["%1 KiB", "%1 MiB", "%1 GiB", "%1 TiB"];
    if n < 1024 {
        return trf("%1 B", &[&n]);
    }
    let mut v = n as f64 / 1024.0;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    let d = if v < 10.0 { 1 } else { 0 };
    match i {
        0 => trf("%1 KiB", &[&num(v, d)]),
        1 => trf("%1 MiB", &[&num(v, d)]),
        2 => trf("%1 GiB", &[&num(v, d)]),
        _ => trf("%1 TiB", &[&num(v, d)]),
    }
}

// Local time (y, m, d, h, min, day of the year)
pub(crate) fn local(t: i64) -> (i32, i32, i32, i32, i32, i32) {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let t = t as libc::time_t;
    unsafe { libc::localtime_r(&t, &mut tm) };
    (
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_yday,
    )
}

// "Today, 14:32", "Yesterday, 09:10", otherwise the date in the order of the language (catalog)
pub fn date(t: i64, now: i64) -> String {
    let (y, mo, d, h, mi, yd) = local(t);
    let hm = format!("{h:02}:{mi:02}");
    let (ny, _, _, _, _, nyd) = local(now);
    let (py, _, _, _, _, pyd) = local(now - 86400);
    if (y, yd) == (ny, nyd) {
        trf("Today, %1", &[&hm])
    } else if (y, yd) == (py, pyd) {
        trf("Yesterday, %1", &[&hm])
    } else {
        trf(
            "%1-%2-%3 %4",
            &[&y, &format!("{mo:02}"), &format!("{d:02}"), &hm],
        )
    }
}

pub fn count(n: usize) -> String {
    if n == 1 {
        trf("%1 item", &[&n])
    } else {
        trf("%1 items", &[&n])
    }
}

// Free space of the file system that contains dir
pub fn free(dir: &Path) -> Option<u64> {
    let c = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0)
        .then(|| s.f_bavail as u64 * s.f_frsize as u64)
}

pub fn error(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::PermissionDenied => tr("permission denied").into(),
        io::ErrorKind::NotFound => tr("not found").into(),
        io::ErrorKind::NotADirectory => tr("not a folder").into(),
        _ => e.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(name: &str, is_dir: bool, size: u64, mtime: i64) -> Entry {
        Entry {
            name: name.into(),
            path: format!("/x/{name}"),
            is_dir,
            size,
            mtime,
            exec: false,
            created: mtime,
            mode: 0o644,
            uid: 0,
            kind: String::new(),
        }
    }

    fn names(v: &[Entry]) -> Vec<&str> {
        v.iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn natural_order() {
        let mut v = vec!["photo 10", "Photo 2", "école", "Zèbre", "a", "photo 02b"];
        v.sort_by(|a, b| natural(a, b));
        assert_eq!(
            v,
            ["a", "école", "Photo 2", "photo 02b", "photo 10", "Zèbre"]
        );
    }

    #[test]
    fn sort_mixes_folders_and_files() {
        let mut v = vec![
            e("b.txt", false, 5, 3),
            e("Z", true, 4096, 1),
            e("a.txt", false, 50, 2),
            e("c", true, 0, 9),
        ];
        sort(&mut v, Key::Name, false);
        assert_eq!(names(&v), ["a.txt", "b.txt", "c", "Z"]);
        sort(&mut v, Key::Name, true);
        assert_eq!(names(&v), ["Z", "c", "b.txt", "a.txt"]);
        // a folder counts for a size of 0
        sort(&mut v, Key::Size, true);
        assert_eq!(names(&v), ["a.txt", "b.txt", "Z", "c"]);
        sort(&mut v, Key::Date, false);
        assert_eq!(names(&v), ["Z", "a.txt", "b.txt", "c"]);
    }

    #[test]
    fn filter_ignores_case_and_accents() {
        assert!(contains("Écoles-2024.PDF", "ecole"));
        assert!(contains("Écoles-2024.PDF", "pdf"));
        assert!(!contains("notes.txt", "pdf"));
        assert!(fuzzy("src/Écoles-2024.PDF", "ec24").is_some());
        assert!(fuzzy("src/main.rs", "mrs").is_some());
        assert!(fuzzy("src/main.rs", "rsm").is_none());
        assert!(fuzzy("a/budget.txt", "bud txt").is_some());
        assert!(fuzzy("a/budget.txt", "bud pdf").is_none());
        assert!(fuzzy("docs/readme.md", "readme") > fuzzy("readme/docs/a.md", "readme"));
    }

    #[test]
    fn permissions_like_ls() {
        assert_eq!(permissions(0o755), "rwxr-xr-x");
        assert_eq!(permissions(0o640), "rw-r-----");
    }

    #[test]
    fn glob() {
        assert!(glob_match("Rapport.PDF", "*.pdf"));
        assert!(glob_match("a1.txt", "a?.txt"));
        assert!(!glob_match("a12.txt", "a?.txt"));
        assert!(glob_match("photo vacances.jpg", "vacances"));
        assert!(glob_match("x", "*"));
        assert!(!glob_match("notes.txt", "*.pdf"));
        assert!(glob_match("a.tar.gz", "*.tar.*"));
        assert!(!glob_match("a", ""));
    }

    #[test]
    fn sizes() {
        // English texts whatever the language of the session (the catalog is read once)
        unsafe { std::env::set_var("FILI_LANG", "en") };
        assert_eq!(size(512), "512 B");
        assert_eq!(size(1536), "1.5 KiB");
        assert_eq!(size(20 * 1024 * 1024), "20 MiB");
    }

    #[test]
    fn lists_a_folder() {
        let dir = std::env::temp_dir().join(format!("fili-file-test-{}", std::process::id()));
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join(".cache"), "x").unwrap();
        std::os::unix::fs::symlink(dir.join("sub"), dir.join("lien")).unwrap();
        std::os::unix::fs::symlink(dir.join("absent"), dir.join("cassé")).unwrap();
        let mut v = list(&dir).unwrap();
        sort(&mut v, Key::Name, false);
        assert_eq!(names(&v), [".cache", "cassé", "lien", "sub"]);
        assert!(v[0].hidden() && v[2].is_dir);
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod walk_tests {
    use super::*;

    #[test]
    fn walk_goes_all_levels() {
        let root = std::env::temp_dir().join(format!("fili-walk-{}", std::process::id()));
        let deep = root.join("a/b/c/d");
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("target.txt"), "x").unwrap();
        let mut all = Vec::new();
        walk(&root, false, false, 1000, |b| {
            all.extend(b);
            true
        });
        let _ = fs::remove_dir_all(&root);
        let names: Vec<_> = all.iter().map(|e| e.name.clone()).collect();
        assert!(
            names.contains(&"a/b/c/d/target.txt".to_string()),
            "{names:?}"
        );
    }

    fn tree(tag: &str, dirs: &[&str]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("fili-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for d in dirs {
            fs::create_dir_all(root.join(d)).unwrap();
            fs::write(root.join(d).join("f.txt"), "x").unwrap();
        }
        root
    }

    fn names(root: &Path, mounts: &[PathBuf]) -> Vec<String> {
        let mut all = Vec::new();
        walk_with(root, false, false, 100_000, mounts, |b| {
            all.extend(b.into_iter().map(|e| e.name));
            true
        });
        all.sort();
        all
    }

    #[test]
    fn walk_lists_but_does_not_enter_skipped_folders() {
        let root = tree(
            "skip",
            &["src", "node_modules/dep", "proj/target", "plain/target"],
        );
        fs::write(root.join("proj/Cargo.toml"), "").unwrap();
        let n = names(&root, &[]);
        let _ = fs::remove_dir_all(&root);
        assert!(
            n.contains(&"node_modules".to_string()) && !n.contains(&"node_modules/dep".to_string()),
            "{n:?}"
        );
        assert!(
            n.contains(&"proj/target".to_string()) && !n.contains(&"proj/target/f.txt".to_string()),
            "{n:?}"
        );
        assert!(
            n.contains(&"plain/target/f.txt".to_string()),
            "a target folder without Cargo.toml is walked: {n:?}"
        );
        assert!(n.contains(&"src/f.txt".to_string()));
    }

    #[test]
    fn walk_does_not_enter_slow_mounts_below_the_root() {
        let root = tree("mnt", &["cloud/deep", "local"]);
        let mount = root.join("cloud");
        let below = names(&root, std::slice::from_ref(&mount));
        let inside = names(&mount, std::slice::from_ref(&mount));
        let within = names(&root.join("cloud/deep"), std::slice::from_ref(&mount));
        let _ = fs::remove_dir_all(&root);
        assert!(
            below.contains(&"cloud".to_string()) && !below.contains(&"cloud/f.txt".to_string()),
            "{below:?}"
        );
        assert!(below.contains(&"local/f.txt".to_string()));
        assert!(
            inside.contains(&"deep/f.txt".to_string()),
            "searching from the mount point itself walks it: {inside:?}"
        );
        assert!(within.contains(&"f.txt".to_string()), "{within:?}");
    }

    #[test]
    fn slow_mounts_are_network_and_fuse() {
        let info = "45 34 0:43 / /home/ana/iCloud rw - fuse.rclone icloud: rw\n\
                    46 34 0:44 / /mnt/nas\\040share rw - cifs //nas/share rw\n\
                    47 34 8:1 / /home rw - btrfs /dev/sda1 rw\n\
                    48 34 0:45 / /srv/nfs rw - nfs4 host:/x rw\n";
        assert_eq!(
            slow_mounts(info),
            vec![
                PathBuf::from("/home/ana/iCloud"),
                PathBuf::from("/mnt/nas share"),
                PathBuf::from("/srv/nfs")
            ]
        );
    }
}
