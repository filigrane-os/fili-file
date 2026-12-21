// The calls into libc and Qt that have no safe Rust API: the only module with unsafe code besides the cxx-qt bridge (main.rs
// opts it in), each block with the reason it is sound. Everything else uses the safe functions below.
use std::{
    ffi::{CStr, CString},
    fs::File,
    io,
    net::UdpSocket,
    os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd},
    path::Path,
};

use cxx_qt_lib::{QMessageLogContext, QString, QtMsgType};

/// The real user id of the process.
pub fn uid() -> u32 {
    // SAFETY: getuid takes no argument, cannot fail and touches no memory of ours
    unsafe { libc::getuid() }
}

/// The effective user id of the process.
pub fn euid() -> u32 {
    // SAFETY: geteuid takes no argument, cannot fail and touches no memory of ours
    unsafe { libc::geteuid() }
}

/// A moment in the local time zone.
pub struct LocalTime {
    pub year: i32,
    /// 1 to 12
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    /// Day of the year, from 0
    pub yday: i32,
}

/// `secs` (seconds since the epoch) in the local time zone; the epoch itself if the time cannot be converted.
pub fn local_time(secs: i64) -> LocalTime {
    // SAFETY: libc::tm is plain old data (integers and a pointer), for which all zeroes is a valid value
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers come from references to live locals; localtime_r only writes into `tm` (on failure it leaves
    // it untouched, as before)
    unsafe { libc::localtime_r(&raw const secs, &raw mut tm) };
    LocalTime {
        year: tm.tm_year + 1900,
        month: tm.tm_mon + 1,
        day: tm.tm_mday,
        hour: tm.tm_hour,
        minute: tm.tm_min,
        second: tm.tm_sec,
        yday: tm.tm_yday,
    }
}

/// The login name of `uid` in the password database.
pub fn user_name(uid: u32) -> Option<String> {
    // SAFETY: getpwuid returns null or a pointer to a static record; it is read right away, before any other call of the
    // password database (the only caller holds a lock)
    let p = unsafe { libc::getpwuid(uid) };
    if p.is_null() {
        return None;
    }
    // SAFETY: a non-null record holds a NUL-terminated pw_name, valid until the next call of the database
    Some(
        unsafe { CStr::from_ptr((*p).pw_name) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// Bytes free for an ordinary user on the file system that contains `dir`.
pub fn free_space(dir: &Path) -> Option<u64> {
    let c = CString::new(dir.as_os_str().as_encoded_bytes()).ok()?;
    // SAFETY: libc::statvfs is plain old data, for which all zeroes is a valid value
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c` is NUL-terminated and alive for the call; statvfs only writes into `s`
    (unsafe { libc::statvfs(c.as_ptr(), &raw mut s) } == 0).then(|| s.f_bavail * s.f_frsize)
}

/// A new inotify descriptor, with no watch yet.
pub fn inotify_init() -> io::Result<OwnedFd> {
    // SAFETY: inotify_init1 takes only flags; the result is checked before use
    let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` is a fresh descriptor that nothing else owns: the OwnedFd closes it when dropped
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// Watches `dir` for `mask` on the inotify descriptor `fd`: the watch descriptor, negative on failure.
pub fn add_watch(fd: BorrowedFd<'_>, dir: &Path, mask: u32) -> i32 {
    let Ok(c) = CString::new(dir.as_os_str().as_encoded_bytes()) else {
        return -1;
    };
    // SAFETY: `c` is NUL-terminated and alive for the call; `fd` is borrowed, hence open
    unsafe { libc::inotify_add_watch(fd.as_raw_fd(), c.as_ptr(), mask) }
}

/// Stops the watch `wd` of the inotify descriptor `fd`.
pub fn rm_watch(fd: BorrowedFd<'_>, wd: i32) {
    // SAFETY: plain integers; `fd` is borrowed, hence open; an unknown `wd` only makes the call fail
    unsafe { libc::inotify_rm_watch(fd.as_raw_fd(), wd) };
}

/// An inotify descriptor watching `dir` for `mask`, as a file: each successful read is a batch of events.
pub fn inotify(dir: &Path, mask: u32) -> Option<File> {
    let fd = inotify_init().ok()?;
    let file = File::from(fd);
    (add_watch(file.as_fd(), dir, mask) >= 0).then_some(file)
}

/// Waits up to `timeout_ms` (negative: forever) for `events` (POLLIN, POLLPRI...) on `fd`: whether they came.
pub fn wait_for(fd: BorrowedFd<'_>, events: i16, timeout_ms: i32) -> io::Result<bool> {
    let mut pfd = libc::pollfd {
        fd: fd.as_raw_fd(),
        events,
        revents: 0,
    };
    // SAFETY: one pollfd, from a live local; `fd` is borrowed, hence open for the call
    match unsafe { libc::poll(&raw mut pfd, 1, timeout_ms) } {
        n if n < 0 => Err(io::Error::last_os_error()),
        n => Ok(n > 0),
    }
}

/// Names the calling thread `name` (the kernel keeps 15 bytes).
pub fn set_thread_name(name: &CStr) {
    // SAFETY: PR_SET_NAME reads a NUL-terminated string, which `name` is for the length of the call
    unsafe { libc::prctl(libc::PR_SET_NAME, name.as_ptr() as libc::c_ulong, 0, 0, 0) };
}

/// A UDP socket bound to 0.0.0.0:`port` with the address and the port shared (`SO_REUSEADDR`, `SO_REUSEPORT`), which the
/// standard library cannot set before binding.
pub fn shared_udp_socket(port: u16) -> Option<UdpSocket> {
    // SAFETY: socket takes only integers; the result is checked before use
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return None;
    }
    // SAFETY: `fd` is a fresh descriptor that nothing else owns: the OwnedFd closes it on every early return
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    let one: libc::c_int = 1;
    let int_len = libc::socklen_t::try_from(size_of::<libc::c_int>()).ok()?;
    for opt in [libc::SO_REUSEADDR, libc::SO_REUSEPORT] {
        // SAFETY: the option value points to a live c_int whose size is passed along; `fd` is open
        unsafe {
            libc::setsockopt(
                fd.as_raw_fd(),
                libc::SOL_SOCKET,
                opt,
                (&raw const one).cast(),
                int_len,
            )
        };
    }
    let addr = libc::sockaddr_in {
        sin_family: libc::sa_family_t::try_from(libc::AF_INET).ok()?,
        sin_port: port.to_be(),
        sin_addr: libc::in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };
    let addr_len = libc::socklen_t::try_from(size_of::<libc::sockaddr_in>()).ok()?;
    // SAFETY: the address points to a live sockaddr_in whose size is passed along; `fd` is open
    if unsafe { libc::bind(fd.as_raw_fd(), (&raw const addr).cast(), addr_len) } != 0 {
        return None;
    }
    Some(UdpSocket::from(fd))
}

/// Sets (`Some`) or removes (`None`) an environment variable of the process. Only for the moments when no other thread
/// reads the environment: the spare before it starts its window, the tests.
pub fn set_env(key: &str, value: Option<&std::ffi::OsStr>) {
    // SAFETY: the callers change the environment while nothing else reads it concurrently: the spare when it is
    // started or claimed (its window is not shown yet: Qt reads the variables when it does), the tests for variables
    // that they alone read or that they all set to the same value
    unsafe {
        match value {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }
}

// Qt has no Rust API to install a message handler (cxx-qt-lib only formats messages), so the function is declared here by its
// symbol in libQt6Core: qInstallMessageHandler(QtMessageHandler), whose handler takes (QtMsgType, const QMessageLogContext &,
// const QString &): C++ references are plain pointers in the C calling convention, and QtMsgType is an int. The symbol is
// checked at link time: if a Qt version renames it, the build fails instead of silently losing the messages.
pub type QtHandler = extern "C" fn(QtMsgType, &QMessageLogContext<'_>, &QString);

unsafe extern "C" {
    #[link_name = "_Z22qInstallMessageHandlerPFv9QtMsgTypeRK18QMessageLogContextRK7QStringE"]
    fn q_install_message_handler(handler: Option<QtHandler>) -> Option<QtHandler>;
}

/// Makes `handler` receive every message of Qt from now on.
pub fn install_qt_message_handler(handler: QtHandler) {
    // SAFETY: the signature matches the C++ declaration (see above); the handler is a plain function, valid for the whole
    // program, and Qt may call it from any thread, which it supports (it only takes locks of its own)
    unsafe { q_install_message_handler(Some(handler)) };
}
