// Pictures of a video taken over its whole length. The first one is its thumbnail, made with the folder's; the
// others are made on the first hover in the icon view, where they are shown in turn. By ffmpeg, kept in
// ~/.cache/filigrane/thumbs; without ffmpeg the icon stays.
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const FRAMES: u32 = 12;
// Longest one ffprobe or ffmpeg run may take, in seconds (a damaged file, a share that stopped answering)
const LIMIT: &str = "10";

pub fn dir(cache: &Path, video: &str, mtime: i64, size: u64) -> PathBuf {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (video, mtime, size, "scrub").hash(&mut h);
    cache.join(format!("filigrane/thumbs/{:016x}", h.finish()))
}

// Only local files are read: a playlist named like a video must not make ffmpeg reach for the network
fn tool(name: &str) -> Command {
    let mut c = Command::new("timeout");
    c.args([LIMIT, name, "-v", "error", "-protocol_whitelist", "file"])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    c
}

fn duration(video: &str) -> Option<f64> {
    let out = tool("ffprobe")
        .args(["-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(video)
        .output()
        .ok()?;
    let d: f64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
    (d.is_finite() && d > 0.0).then_some(d)
}

// Makes the missing ones of the first `count` pictures of `video` in `dir` (0.jpg, 1.jpg…), telling `ready` how
// many are there after each one. Stops as soon as `wanted` says the pointer left; the next hover goes on from there.
pub fn frames(
    video: &str,
    dir: &Path,
    count: u32,
    wanted: impl Fn() -> bool,
    mut ready: impl FnMut(u32),
) {
    let mut length = None;
    for i in 0..count {
        let out = dir.join(format!("{i}.jpg"));
        if !out.exists() {
            if !wanted() {
                return;
            }
            let Some(d) = length.or_else(|| duration(video)) else {
                return;
            };
            length = Some(d);
            if std::fs::create_dir_all(dir).is_err() {
                return;
            }
            // Written aside then renamed: a picture that exists is complete
            let part = dir.join(format!("{i}.{:?}.part", std::thread::current().id()));
            let at = d * (f64::from(i) + 0.5) / f64::from(FRAMES);
            let ok = tool("ffmpeg")
                .args(["-threads", "1", "-ss", &format!("{at:.3}"), "-i"])
                .arg(video)
                .args([
                    "-an",
                    "-sn",
                    "-frames:v",
                    "1",
                    "-vf",
                    "scale=128:128:force_original_aspect_ratio=decrease",
                    "-f",
                    "mjpeg",
                    "-y",
                ])
                .arg(&part)
                .stdout(Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
            if !ok || std::fs::rename(&part, &out).is_err() {
                let _ = std::fs::remove_file(&part);
                return;
            }
        }
        ready(i + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_video_gives_its_pictures_and_stops_when_unwanted() {
        let tmp = std::env::temp_dir().join(format!("fili-scrub-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let video = tmp.join("clip.mp4");
        let made = Command::new("ffmpeg")
            .args(["-v", "error", "-f", "lavfi", "-i"])
            .args(["testsrc=duration=3:size=320x180:rate=10", "-y"])
            .arg(&video)
            .status()
            .is_ok_and(|s| s.success());
        // ffmpeg is optional, at run time as here
        if made {
            let video = video.to_str().unwrap();
            let pictures = dir(&tmp, video, 1, 2);
            let mut seen = 0;
            frames(video, &pictures, FRAMES, || false, |n| seen = n);
            assert_eq!(seen, 0);
            frames(video, &pictures, 1, || true, |n| seen = n);
            assert_eq!(seen, 1);
            assert!(!pictures.join("1.jpg").exists());
            frames(video, &pictures, FRAMES, || true, |n| seen = n);
            assert_eq!(seen, FRAMES);
            // Already made: given without running anything
            seen = 0;
            frames(video, &pictures, FRAMES, || false, |n| seen = n);
            assert_eq!(seen, FRAMES);
        }
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
