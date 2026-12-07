//! Printing files: the selection is one job in the Print panel of the system (`fili-print`, which hands it to Épreuve):
//! PDFs, pictures and text files stay where they are and come out one after the other. A folder is skipped; a handful of
//! files at most, so that a careless Ctrl+P on a whole folder does not print a book.
use std::path::PathBuf;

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

/// The arguments of `fili-print` for these files: the user's own files stay (`--keep`); the title is the first name
/// (fili-print adds « +N » itself)
pub fn command_args(app_id: &str, files: &[PathBuf]) -> Vec<String> {
    let name = files
        .first()
        .and_then(|f| f.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut args = vec![
        "--keep".into(),
        "--title".into(),
        name,
        "--app".into(),
        app_id.into(),
    ];
    args.extend(files.iter().map(|f| f.display().to_string()));
    args
}

/// Hands the files to `fili-print`
pub fn print(files: &[PathBuf]) -> std::io::Result<()> {
    std::process::Command::new("fili-print")
        .args(command_args("fili-file", files))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .and_then(|s| {
            if s.success() {
                Ok(())
            } else {
                Err(std::io::Error::other("fili-print failed"))
            }
        })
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
        let args = command_args("fili-file", &got);
        assert_eq!(
            &args[..5],
            ["--keep", "--title", "0.txt", "--app", "fili-file"]
        );
        assert_eq!(args.len(), 5 + MAX);
        assert!(printable("").is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
