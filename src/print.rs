//! Printing files: each file of the selection goes to the Print panel of the system (`fili-print`, through the kit):
//! PDFs, pictures and text files stay where they are. A folder is skipped; a handful of files at most, so that a
//! careless Ctrl+P on a whole folder does not open a hundred panels.
use std::path::{Path, PathBuf};

const MAX: usize = 8;

/// The files to print among `paths` (one per line): folders and missing files skipped, at most [`MAX`]
pub fn printable(paths: &str) -> Vec<PathBuf> {
    paths
        .lines()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .take(MAX)
        .collect()
}

/// The name of a file for the title of the panel
pub fn title(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_are_printed_and_not_too_many() {
        let dir = std::env::temp_dir().join(format!("fili-file-print-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let mut list = vec![
            dir.join("sub").display().to_string(),
            dir.join("gone.pdf").display().to_string(),
        ];
        for i in 0..12 {
            let f = dir.join(format!("{i}.txt"));
            std::fs::write(&f, "x").unwrap();
            list.push(f.display().to_string());
        }
        let got = printable(&list.join("\n"));
        assert_eq!(got.len(), MAX);
        assert!(got.iter().all(|p| p.is_file()));
        assert_eq!(title(&got[0]), "0.txt");
        assert!(printable("").is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
