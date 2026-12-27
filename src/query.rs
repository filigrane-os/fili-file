// What is typed in the search field: words for the fuzzy match, and filters on the type, the size and the date of change.
//   type:image|video|audio|text|pdf|doc|archive|folder, or an extension (type:rs); several (type:gif,jpg) are
//   alternatives, the plural and a space after the colon are accepted (type: videos)
//   size:>10M, size:<=500k, size:1G (at least); files only
//   modified:today|yesterday|week|month|year, modified:<7d (within), modified:>1y (older), modified:2026-12(-07)
// French spellings work too (taille:, modifié:, dossier, hier, semaine, 7j...). A filter still being typed, or with a
// value that means nothing, is ignored.
use crate::{fs, icons};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Cmp {
    Less,
    AtMost,
    More,
    AtLeast,
}

#[derive(Debug, PartialEq)]
enum When {
    // Local day
    Day(i32, i32, i32),
    // Year, and month if given
    Period(i32, Option<i32>),
    // Age in seconds: within, or older
    Within(i64),
    Older(i64),
}

#[derive(Debug, Default)]
pub struct Query {
    pub words: String,
    types: Vec<String>,
    sizes: Vec<(Cmp, u64)>,
    dates: Vec<When>,
}

const DAY: i64 = 86_400;

fn comparison(v: &str) -> (Option<Cmp>, &str) {
    for (p, c) in [
        (">=", Cmp::AtLeast),
        ("<=", Cmp::AtMost),
        (">", Cmp::More),
        ("<", Cmp::Less),
    ] {
        if let Some(rest) = v.strip_prefix(p) {
            return (Some(c), rest);
        }
    }
    (None, v)
}

// "1.5g" -> ("1.5", "g")
fn number(v: &str) -> (&str, &str) {
    let at = v
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',')
        .unwrap_or(v.len());
    v.split_at(at)
}

// a size typed by the user, non-negative, saturating float to int cast
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn size(v: &str) -> Option<(Cmp, u64)> {
    let (c, v) = comparison(v);
    let (n, unit) = number(v);
    let n: f64 = n.replace(',', ".").parse().ok()?;
    let scale: u64 = match unit {
        "" | "b" | "o" => 1,
        "k" | "kb" | "ko" | "kib" => 1 << 10,
        "m" | "mb" | "mo" | "mib" => 1 << 20,
        "g" | "gb" | "go" | "gib" => 1 << 30,
        "t" | "tb" | "to" | "tib" => 1 << 40,
        _ => return None,
    };
    Some((c.unwrap_or(Cmp::AtLeast), (n * scale as f64) as u64))
}

// date parts (y, m, d, ...)
#[allow(clippy::many_single_char_names)]
fn date(v: &str, now: i64) -> Option<When> {
    let day = |t: i64| {
        let (y, m, d, ..) = fs::local(t);
        When::Day(y, m, d)
    };
    match v {
        "today" | "aujourd'hui" => return Some(day(now)),
        "yesterday" | "hier" => return Some(day(now - DAY)),
        "week" | "semaine" => return Some(When::Within(7 * DAY)),
        "month" | "mois" => return Some(When::Within(30 * DAY)),
        "year" | "annee" | "an" => return Some(When::Within(365 * DAY)),
        _ => {}
    }
    let parts: Vec<&str> = v.split('-').collect();
    if parts[0].len() == 4 && parts[0].parse::<i32>().is_ok() {
        let n: Vec<i32> = parts
            .iter()
            .map(|p| p.parse().ok())
            .collect::<Option<_>>()?;
        return match n[..] {
            [y] => Some(When::Period(y, None)),
            [y, m] => Some(When::Period(y, Some(m))),
            [y, m, d] => Some(When::Day(y, m, d)),
            _ => None,
        };
    }
    let (c, v) = comparison(v);
    let (n, unit) = number(v);
    let unit = match unit {
        "d" | "j" => DAY,
        "w" | "s" => 7 * DAY,
        "m" => 30 * DAY,
        "y" | "a" => 365 * DAY,
        _ => return None,
    };
    let age = n.parse::<i64>().ok()?.saturating_mul(unit);
    Some(match c {
        Some(Cmp::More | Cmp::AtLeast) => When::Older(age),
        _ => When::Within(age),
    })
}

// The words of the search text, a type filter written with spaces ("type: gif, jpg") made into one
fn tokens(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for word in text.split_whitespace() {
        match out.last_mut() {
            Some(last) if (open || word.starts_with(',')) && !word.contains(':') => {
                last.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
        open = out.last().is_some_and(|t| {
            t.split_once(':').is_some_and(|(k, v)| {
                matches!(
                    k.chars().map(fs::fold).collect::<String>().as_str(),
                    "type" | "kind"
                ) && (v.is_empty() || v.ends_with(','))
            })
        });
    }
    out
}

impl Query {
    pub fn parse(text: &str, now: i64) -> Query {
        let mut q = Query::default();
        let mut words = Vec::new();
        let tokens = tokens(text);
        for word in &tokens {
            let word = word.as_str();
            let Some((key, value)) = word.split_once(':') else {
                words.push(word);
                continue;
            };
            let value: String = value.chars().map(fs::fold).collect();
            match key.chars().map(fs::fold).collect::<String>().as_str() {
                "type" | "kind" => q.types.extend(
                    value
                        .split(',')
                        .map(|v| v.trim_start_matches('.').to_string())
                        .filter(|v| !v.is_empty()),
                ),
                "size" | "taille" => q.sizes.extend(size(&value)),
                "modified" | "modifie" => q.dates.extend(date(&value, now)),
                // Any other colon is part of a name
                _ => words.push(word),
            }
        }
        q.words = words.join(" ");
        q
    }

    // Nothing to look for yet: only a filter being typed ("type:")
    pub fn is_empty(&self) -> bool {
        self.words.is_empty() && self.types.is_empty() && !self.needs_metadata()
    }

    // The size and the date are not in the search index unless asked for
    pub fn needs_metadata(&self) -> bool {
        !self.sizes.is_empty() || !self.dates.is_empty()
    }

    pub fn by_size(&self) -> bool {
        !self.sizes.is_empty()
    }

    pub fn by_date(&self) -> bool {
        !self.dates.is_empty()
    }

    pub fn matches(&self, e: &fs::Entry, now: i64) -> bool {
        (self.types.is_empty() || self.types.iter().any(|t| is_type(e, t)))
            && self.sizes.iter().all(|&(c, n)| {
                !e.is_dir
                    && match c {
                        Cmp::Less => e.size < n,
                        Cmp::AtMost => e.size <= n,
                        Cmp::More => e.size > n,
                        Cmp::AtLeast => e.size >= n,
                    }
            })
            && self.dates.iter().all(|w| {
                let (y, m, d, ..) = fs::local(e.mtime);
                match *w {
                    When::Day(wy, wm, wd) => (y, m, d) == (wy, wm, wd),
                    When::Period(wy, wm) => y == wy && wm.is_none_or(|wm| m == wm),
                    When::Within(age) => now - e.mtime <= age,
                    When::Older(age) => now - e.mtime > age,
                }
            })
    }
}

// The search text with this filter ("size:>1M") in place of any other of the same kind, the words and the other
// filters kept. A filter without a value ("size:") removes it.
pub fn with_filter(text: &str, filter: &str) -> String {
    let key = |word: &str| {
        let (k, _) = word.split_once(':')?;
        match k.chars().map(fs::fold).collect::<String>().as_str() {
            "type" | "kind" => Some("type"),
            "size" | "taille" => Some("size"),
            "modified" | "modifie" => Some("modified"),
            _ => None,
        }
    };
    let new = key(filter);
    let mut words = tokens(text);
    words.retain(|w| new.is_none() || key(w) != new);
    if !filter.ends_with(':') {
        words.push(filter.to_string());
    }
    words.join(" ")
}

// The n first items in the order of `cmp`, sorted: a search keeps a few hundred results out of hundreds of thousands,
// sorting them all at each key would freeze the window
pub fn best<T>(items: &mut Vec<T>, n: usize, mut cmp: impl FnMut(&T, &T) -> std::cmp::Ordering) {
    if n < items.len() {
        items.select_nth_unstable_by(n, &mut cmp);
        items.truncate(n);
    }
    items.sort_by(cmp);
}

fn is_type(e: &fs::Entry, wanted: &str) -> bool {
    if matches!(
        wanted,
        "folder" | "folders" | "dossier" | "dossiers" | "dir"
    ) {
        return e.is_dir;
    }
    if e.is_dir {
        return false;
    }
    let name = e.path.rsplit('/').next().unwrap_or(&e.path);
    let ext = name
        .rsplit_once('.')
        .filter(|(stem, _)| !stem.is_empty())
        .map(|(_, x)| x.to_lowercase())
        .unwrap_or_default();
    let mime = |prefix: &str| icons::mime_type(name).is_some_and(|m| m.starts_with(prefix));
    match wanted {
        "image" | "images" | "photo" | "photos" => mime("image/"),
        "video" | "videos" => mime("video/"),
        "audio" | "audios" | "music" | "musique" => mime("audio/"),
        "text" | "texte" | "textes" => mime("text/"),
        "archive" | "archives" => [
            "zip", "tar", "gz", "tgz", "xz", "bz2", "zst", "7z", "rar", "iso",
        ]
        .contains(&ext.as_str()),
        "doc" | "docs" | "document" | "documents" => [
            "pdf", "doc", "docx", "odt", "rtf", "txt", "md", "xls", "xlsx", "ods", "csv", "ppt",
            "pptx", "odp",
        ]
        .contains(&ext.as_str()),
        other => ext == other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, size: u64, mtime: i64) -> fs::Entry {
        fs::Entry {
            name: path.into(),
            path: format!("/x/{path}"),
            is_dir: false,
            size,
            mtime,
            exec: false,
            created: 0,
            mode: 0,
            uid: 0,
            kind: String::new(),
        }
    }

    // 2026-12-07 12:00 UTC: far from midnight in any usual time zone
    const NOW: i64 = 1_796_644_800;

    #[test]
    fn words_and_filters_are_told_apart() {
        let q = Query::parse("holiday type:pdf a:b size:>1M modified:week", NOW);
        assert_eq!(q.words, "holiday a:b");
        assert_eq!(q.types, ["pdf"]);
        assert_eq!(q.sizes, [(Cmp::More, 1 << 20)]);
        assert_eq!(q.dates, [When::Within(7 * DAY)]);
        assert!(q.needs_metadata());
    }

    #[test]
    fn types_by_family_in_a_list_or_after_a_space() {
        for text in [
            "type:gif,jpg",
            "type: gif, jpg",
            "type: gif ,jpg",
            "type:images",
            "type: Photos",
        ] {
            let q = Query::parse(text, NOW);
            assert!(q.matches(&file("a.gif", 1, 0), NOW), "{text}");
            assert!(q.matches(&file("a.jpg", 1, 0), NOW), "{text}");
            assert!(!q.matches(&file("a.pdf", 1, 0), NOW), "{text}");
            assert!(q.words.is_empty(), "{text}");
        }
        assert!(Query::parse("type: vidéos", NOW).matches(&file("a.mp4", 1, 0), NOW));
        assert!(Query::parse("type:documents", NOW).matches(&file("a.pdf", 1, 0), NOW));
        let q = Query::parse("type: video holiday", NOW);
        assert_eq!(
            (q.types.as_slice(), q.words.as_str()),
            (&["video".to_string()][..], "holiday")
        );
        assert_eq!(
            with_filter("a type: gif, jpg", "type:video"),
            "a type:video"
        );
    }

    #[test]
    fn a_filter_being_typed_filters_nothing() {
        let q = Query::parse("type: size:> modified:xy", NOW);
        assert!(q.words.is_empty() && !q.needs_metadata());
        assert!(q.matches(&file("a", 1, 0), NOW));
    }

    #[test]
    fn a_filter_being_typed_is_not_a_search() {
        assert!(Query::parse("type: size:>", NOW).is_empty());
        assert!(!Query::parse("type:p", NOW).is_empty());
        assert!(!Query::parse("a type:", NOW).is_empty());
    }

    #[test]
    fn the_best_are_the_head_of_the_full_sort() {
        let all: Vec<u32> = (0..1000).map(|i| (i * 7919) % 1000).collect();
        for n in [0, 1, 500, 1000, 2000] {
            let mut some = all.clone();
            best(&mut some, n, std::cmp::Ord::cmp);
            assert_eq!(
                some,
                (0..u32::try_from(n.min(1000)).unwrap()).collect::<Vec<_>>(),
                "{n}"
            );
        }
    }

    #[test]
    fn a_chosen_filter_replaces_the_one_of_its_kind() {
        let text = "report taille:>1M type:pdf";
        assert_eq!(with_filter(text, "size:>10M"), "report type:pdf size:>10M");
        assert_eq!(with_filter(text, "size:"), "report type:pdf");
        assert_eq!(with_filter("", "modified:today"), "modified:today");
    }

    #[test]
    fn size_and_type() {
        let q = Query::parse("taille:>=1,5Ko type:rs type:.md", NOW);
        assert!(q.matches(&file("src/a.rs", 1536, 0), NOW));
        assert!(q.matches(&file("README.MD", 2000, 0), NOW));
        assert!(!q.matches(&file("src/a.rs", 1535, 0), NOW));
        assert!(!q.matches(&file("a.txt", 9000, 0), NOW));
        let range = Query::parse("size:>10 size:<20", NOW);
        assert!(range.matches(&file("a", 15, 0), NOW));
        assert!(!range.matches(&file("a", 20, 0), NOW));
    }

    #[test]
    fn folders_have_a_type_but_no_size() {
        let mut dir = file("photos", 4096, 0);
        dir.is_dir = true;
        assert!(Query::parse("type:dossier", NOW).matches(&dir, NOW));
        assert!(!Query::parse("size:>1", NOW).matches(&dir, NOW));
    }

    #[test]
    fn dates() {
        let today = file("a", 0, NOW - 60);
        let old = file("b", 0, NOW - 400 * DAY);
        for text in [
            "modified:today",
            "modified:week",
            "modifié:<3j",
            "modified:2026-12",
            "modified:2026",
        ] {
            let q = Query::parse(text, NOW);
            assert!(q.matches(&today, NOW), "{text}");
            assert!(!q.matches(&old, NOW), "{text}");
        }
        let older = Query::parse("modified:>1y", NOW);
        assert!(older.matches(&old, NOW) && !older.matches(&today, NOW));
        assert!(Query::parse("modified:hier", NOW).matches(&file("c", 0, NOW - DAY), NOW));
    }
}
