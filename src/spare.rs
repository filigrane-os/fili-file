// Resident mode ("spare"): with `resident = true` in fili-file.toml, a spare Casier is kept loaded in the background
// (`fili-file --spare`: interface built, window hidden, no folder read). Opening Casier then only claims the spare,
// which shows its window at once, and a new spare loads for the next time. It costs memory (see the setting's help in
// Settings); without the setting nothing runs. No Qt here: tested by cargo test.
use std::{
    env, fs,
    io::{Read, Write},
    os::unix::{
        net::{UnixListener, UnixStream},
        process::CommandExt,
    },
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

// Variables of the launch that the claimed window takes over (search path, terminal). They are kept with the claim and
// read through `var`, never written to the environment: the claim arrives on the serve thread while Qt's threads run,
// and setenv there races with their getenv (undefined behaviour in glibc). The compositor's focus token is not passed:
// Qt only takes it from the environment, and niri focuses the window anyway when it is first shown.
const LAUNCH_ENV: [&str; 2] = ["PATH", "TERMINAL"];
// Variables of a launch's focus token, kept away from a spare (Qt would spend a stale token on the claimed window)
const TOKEN_ENV: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];
// Variable that makes a new spare wait this many seconds before it loads (a launch just finished: not during its start)
const DELAY_ENV: &str = "FILI_SPARE_DELAY";
// Identity of the binary the spare runs, taken when it binds: a claim from another build (upgrade) is refused
static EXE_ID: OnceLock<String> = OnceLock::new();
// The first folder of a waiting spare was loaded without recording the visit: the claim records it
static WARM: AtomicBool = AtomicBool::new(false);

// A spare that has not been claimed yet (nothing it does counts as use: no visit is recorded)
pub fn waiting() -> bool {
    is_spare() && CLAIM.get().is_none()
}

// Only as the first argument, like the other subcommands (a folder called "--spare" is not a spare)
pub fn is_spare() -> bool {
    is_spare_args(&env::args().collect::<Vec<_>>())
}

fn is_spare_args(args: &[String]) -> bool {
    args.get(1).is_some_and(|a| a == "--spare")
}

// The waiting spare loaded its first folder without recording the visit
pub fn note_warm() {
    WARM.store(true, Ordering::SeqCst);
}

// True once, after the claim, if the visit of the warm folder is still to record
pub fn take_warm() -> bool {
    !waiting() && WARM.swap(false, Ordering::SeqCst)
}

// The directory is private (0700) from its creation: no other user can reach the socket
fn socket() -> Option<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let dir = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join("fili");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)
        .ok()?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).ok()?;
    Some(dir.join("fili-file-spare.sock"))
}

// The running binary, even if it was replaced since (Linux appends " (deleted)")
fn exe_path() -> Option<PathBuf> {
    let exe = env::current_exe().ok()?;
    let text = exe.to_string_lossy();
    Some(
        text.strip_suffix(" (deleted)")
            .map_or(exe.clone(), PathBuf::from),
    )
}

// Device, inode and modification time of the installed binary: changes when an update replaces it
fn exe_id() -> String {
    use std::os::unix::fs::MetadataExt;
    exe_path()
        .and_then(|p| fs::metadata(p).ok())
        .map_or(String::new(), |m| {
            format!("{}:{}:{}", m.dev(), m.ino(), m.mtime())
        })
}

// What a claim carries: the arguments, the working folder and the variables (LAUNCH_ENV) of the launch that the spare
// takes over
type Claim = (Vec<String>, String, Vec<(String, String)>);
static CLAIM: OnceLock<Claim> = OnceLock::new();

// Arguments of this launch (the claim's if the spare was claimed)
pub fn args() -> Vec<String> {
    CLAIM
        .get()
        .map_or_else(|| env::args().skip(1).collect(), |(a, _, _)| a.clone())
}

// A variable of this launch: the claim's value for LAUNCH_ENV (the spare's own when the launch had none), else the
// environment of the process
pub fn var(key: &str) -> Option<String> {
    CLAIM
        .get()
        .and_then(|(_, _, launch)| launch_var(launch, key))
        .or_else(|| env::var(key).ok())
}

fn launch_var(launch: &[(String, String)], key: &str) -> Option<String> {
    LAUNCH_ENV
        .contains(&key)
        .then(|| {
            launch
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        })
        .flatten()
}

pub fn cwd() -> Option<String> {
    CLAIM.get().map(|(_, c, _)| c.clone()).or_else(|| {
        env::current_dir()
            .ok()
            .map(|d| d.to_string_lossy().into_owned())
    })
}

// A launch that a spare can take over: no file chooser, no option other than --info
pub fn claimable(args: &[String]) -> bool {
    args.iter().all(|a| a == "--info" || !a.starts_with("--"))
        && args.iter().filter(|a| !a.starts_with("--")).count() <= 1
}

// Message: verb NUL binary id NUL cwd NUL number of variables NUL KEY=VALUE... NUL arg NUL arg ...
fn encode(verb: &str, id: &str, cwd: &str, env: &[(String, String)], args: &[String]) -> Vec<u8> {
    let mut parts = vec![
        verb.to_string(),
        id.to_string(),
        cwd.to_string(),
        env.len().to_string(),
    ];
    parts.extend(env.iter().map(|(k, v)| format!("{k}={v}")));
    parts.extend(args.iter().cloned());
    parts.join("\0").into_bytes()
}

struct Message {
    verb: String,
    id: String,
    cwd: String,
    env: Vec<(String, String)>,
    args: Vec<String>,
}

fn decode(raw: &[u8]) -> Message {
    let text = String::from_utf8_lossy(raw);
    let mut it = text.split('\0').map(String::from);
    let verb = it.next().unwrap_or_default();
    let id = it.next().unwrap_or_default();
    let cwd = it.next().unwrap_or_default();
    let n: usize = it.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let env = it
        .by_ref()
        .take(n)
        .filter_map(|kv| {
            kv.split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
        })
        .collect();
    Message {
        verb,
        id,
        cwd,
        env,
        args: it.collect(),
    }
}

fn ask(msg: &[u8]) -> bool {
    let Some(sock) = socket() else { return false };
    let Ok(mut c) = UnixStream::connect(sock) else {
        return false;
    };
    c.set_read_timeout(Some(Duration::from_secs(5))).ok();
    if c.write_all(msg).is_err() {
        return false;
    }
    c.shutdown(std::net::Shutdown::Write).ok();
    let mut ack = String::new();
    let _ = c.read_to_string(&mut ack);
    ack.trim() == "ok"
}

// Hands the launch to the spare: true if it took it (nothing else to do), false to start normally
pub fn claim(args: &[String]) -> bool {
    let cwd = env::current_dir().map_or(String::new(), |d| d.to_string_lossy().into_owned());
    let env: Vec<(String, String)> = LAUNCH_ENV
        .iter()
        .filter_map(|k| env::var(k).ok().map(|v| (k.to_string(), v)))
        .collect();
    ask(&encode("claim", &exe_id(), &cwd, &env, args))
}

// Resident mode on? The choice made in Settings (state file, key resident) takes precedence over `resident` of fili-file.toml
pub fn enabled() -> bool {
    match crate::bridge::ui_get(
        &fs::read_to_string(crate::bridge::ui_file()).unwrap_or_default(),
        "resident",
    )
    .as_str()
    {
        "1" => true,
        "0" => false,
        _ => crate::config::load().resident,
    }
}

// `fili-file spare on|off|status|auto|start|stop`: on / off = the setting (and the spare at once), status = "on" or
// "off", auto = start the spare if the setting is on (session start), start / stop = the spare only
pub fn control(verb: &str) -> i32 {
    match verb {
        "on" => {
            crate::bridge::ui_store("resident", "1");
            start();
            0
        }
        "off" => {
            crate::bridge::ui_store("resident", "0");
            ask(&encode("quit", "", "", &[], &[]));
            0
        }
        "status" => {
            println!("{}", if enabled() { "on" } else { "off" });
            0
        }
        "stop" => {
            ask(&encode("quit", "", "", &[], &[]));
            0
        }
        "start" => {
            start();
            0
        }
        "auto" => {
            if enabled() {
                start();
            }
            0
        }
        _ => {
            eprintln!("fili-file spare: on, off, status, auto, start or stop");
            2
        }
    }
}

// A detached spare (it exits at once if another one lives)
pub fn start() {
    spawn(0);
}

// The same, loading after a delay: it lives in its own process, so it does not depend on this one staying alive
pub fn start_later(secs: u64) {
    spawn(secs);
}

fn spawn(delay: u64) {
    if let Some(exe) = exe_path() {
        let _ = spare_command(exe, delay).spawn();
    }
}

// In the spare, first thing: waits the delay asked by start_later (the variable stays: spawn sets or removes it for the
// next spare, and nothing else reads it)
pub fn wait_delay() {
    if let Some(s) = env::var(DELAY_ENV).ok().and_then(|v| v.parse::<u64>().ok()) {
        std::thread::sleep(Duration::from_secs(s));
    }
}

// In the spare, before Qt: takes the socket. None if a spare already lives (this one has nothing to do).
pub fn bind() -> Option<UnixListener> {
    use std::os::unix::fs::PermissionsExt;
    let sock = socket()?;
    if sock.exists() {
        if UnixStream::connect(&sock).is_ok() {
            return None;
        }
        let _ = fs::remove_file(&sock);
    }
    let l = UnixListener::bind(&sock).ok()?;
    let _ = fs::set_permissions(&sock, fs::Permissions::from_mode(0o600));
    let _ = EXE_ID.set(exe_id());
    Some(l)
}

// Thread of the spare, blocked on accept: a claim calls `on_claim` (the window shows), then the socket is freed and
// the next spare starts; "quit" ends the process. A claim from a launcher that gave up waiting (it started its own
// window) is dropped: the acknowledgement is written first, and fails if nobody listens. A claim from another build
// of the binary (an update replaced it) is refused: the spare leaves, the launch starts normally.
pub fn serve(listener: UnixListener, on_claim: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut c) = conn else { continue };
            c.set_read_timeout(Some(Duration::from_secs(2))).ok();
            let mut raw = Vec::new();
            let _ = (&mut c).take(1 << 16).read_to_end(&mut raw);
            let msg = decode(&raw);
            match msg.verb.as_str() {
                "claim" => {
                    if EXE_ID.get().is_some_and(|id| *id != msg.id) {
                        free_socket();
                        let _ = c.write_all(b"stale\n");
                        std::process::exit(0);
                    }
                    if c.write_all(b"ok\n").is_err() {
                        continue;
                    }
                    let _ = CLAIM.set((msg.args, msg.cwd, msg.env));
                    free_socket();
                    on_claim();
                    if enabled() {
                        start();
                    }
                    return;
                }
                "quit" => {
                    free_socket();
                    let _ = c.write_all(b"ok\n");
                    std::process::exit(0);
                }
                _ => {}
            }
        }
    });
}

fn free_socket() {
    if let Some(sock) = socket() {
        let _ = fs::remove_file(sock);
    }
}

// The spare's environment is set here, on the child, never on this process: the delay (or none), no focus token
fn spare_command(exe: PathBuf, delay: u64) -> Command {
    let mut cmd = Command::new(exe);
    cmd.arg("--spare")
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    if delay > 0 {
        cmd.env(DELAY_ENV, delay.to_string());
    } else {
        cmd.env_remove(DELAY_ENV);
    }
    for k in TOKEN_ENV {
        cmd.env_remove(k);
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(l: &[&str]) -> Vec<String> {
        l.iter().map(std::string::ToString::to_string).collect()
    }

    #[test]
    fn message_round_trip() {
        let env = vec![("XDG_ACTIVATION_TOKEN".to_string(), "t=k".to_string())];
        let m = decode(&encode(
            "claim",
            "1:2:3",
            "/home/a",
            &env,
            &a(&["--info", "/tmp/x y"]),
        ));
        assert_eq!(
            (m.verb.as_str(), m.id.as_str(), m.cwd.as_str()),
            ("claim", "1:2:3", "/home/a")
        );
        assert_eq!(m.env, env);
        assert_eq!(m.args, a(&["--info", "/tmp/x y"]));
        let m = decode(&encode("quit", "", "", &[], &[]));
        assert_eq!(m.verb, "quit");
        assert!(m.env.is_empty() && m.args.is_empty());
    }

    #[test]
    fn launch_variables_come_from_the_claim() {
        let launch = vec![("PATH".to_string(), "/launch/bin".to_string())];
        assert_eq!(launch_var(&launch, "PATH").as_deref(), Some("/launch/bin"));
        // Missing from the launch: the spare's own value is used
        assert_eq!(launch_var(&launch, "TERMINAL"), None);
        // Only the listed variables are taken over
        let other = vec![("HOME".to_string(), "/x".to_string())];
        assert_eq!(launch_var(&other, "HOME"), None);
    }

    #[test]
    fn a_spare_gets_its_environment_on_the_command() {
        let envs = |c: &Command| -> Vec<(String, Option<String>)> {
            let mut v: Vec<_> = c
                .get_envs()
                .map(|(k, v)| {
                    (
                        k.to_string_lossy().into_owned(),
                        v.map(|v| v.to_string_lossy().into_owned()),
                    )
                })
                .collect();
            v.sort();
            v
        };
        let unset = |k: &str| (k.to_string(), None);
        assert_eq!(
            envs(&spare_command(PathBuf::from("/bin/true"), 3)),
            vec![
                unset("DESKTOP_STARTUP_ID"),
                (DELAY_ENV.to_string(), Some("3".to_string())),
                unset("XDG_ACTIVATION_TOKEN"),
            ]
        );
        assert_eq!(
            envs(&spare_command(PathBuf::from("/bin/true"), 0)),
            vec![
                unset("DESKTOP_STARTUP_ID"),
                unset(DELAY_ENV),
                unset("XDG_ACTIVATION_TOKEN"),
            ]
        );
    }

    #[test]
    fn what_a_spare_can_take() {
        assert!(claimable(&a(&[])));
        assert!(claimable(&a(&["/tmp"])));
        assert!(claimable(&a(&["--info", "/tmp/f"])));
        assert!(!claimable(&a(&["--pick", "open"])));
        assert!(!claimable(&a(&["/a", "/b"])));
        assert!(!claimable(&a(&["--portal"])));
        assert!(!claimable(&a(&["--spare"])));
    }

    #[test]
    fn spare_flag_only_first() {
        assert!(is_spare_args(&a(&["fili-file", "--spare"])));
        assert!(!is_spare_args(&a(&["fili-file", "/dir", "--spare"])));
        assert!(!is_spare_args(&a(&["fili-file", "/dir"])));
        assert!(!is_spare_args(&a(&["fili-file"])));
    }

    #[test]
    fn warm_visit_is_recorded_once_after_the_claim() {
        // Not claimed: the spare still waits, nothing to record yet
        note_warm();
        assert!(!is_spare() || !take_warm());
        // A normal launch is never "waiting": the flag is taken once
        if !is_spare() {
            assert!(take_warm());
            assert!(!take_warm());
        }
    }

    #[test]
    fn socket_is_private_and_single() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("fili-spare-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        // The only test touching the environment
        crate::sys::set_env("XDG_RUNTIME_DIR", Some(dir.as_os_str()));
        let first = bind().expect("first spare takes the socket");
        let mode = |p: PathBuf| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(dir.join("fili")), 0o700);
        assert_eq!(mode(dir.join("fili/fili-file-spare.sock")), 0o600);
        // The listener lives: a second spare has nothing to do
        let l = first;
        std::thread::spawn(move || {
            let _ = l.accept();
        });
        assert!(bind().is_none());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn binary_id_is_stable() {
        assert!(!exe_id().is_empty());
        assert_eq!(exe_id(), exe_id());
    }
}
