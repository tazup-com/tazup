//! tazup-jail: std-only Linux sandbox for the verified-task loop (docs/m3-sandbox-design.md).
//!
//! Usage: `tazup-jail [--] <program> [args...]`. The scratch dir is the current directory; it
//! is the only writable place. Setup, in this process:
//!   1. unshare user + mount + net + pid namespaces (libc via std's existing link; no crates);
//!   2. map the caller's uid/gid to a NON-root id (1000) inside the user namespace, so the
//!      program's execve clears every capability (a root-mapped program could remount / rw);
//!   3. make the mount tree private and the whole tree read-only in one recursive
//!      mount_setattr(2) call, then give the scratch dir its own writable bind mount (kernels
//!      before 5.12: remount each mount read-only, keeping its locked flags);
//!   4. the new net namespace has only a down loopback: no network, not even the host's 127.0.0.1.
//! The program then runs as pid 1 of the new pid namespace, with no_new_privs and
//! PDEATHSIG=SIGKILL: when it exits, or this wrapper is killed (timeout), the kernel kills every
//! process left in the namespace. Any setup failure exits 125 without running the program
//! (fail closed, never an unsandboxed fallback).

#[cfg(target_os = "linux")]
mod jail {
    use std::ffi::CString;
    use std::os::unix::process::CommandExt;
    use std::process::Command;

    extern "C" {
        fn unshare(flags: i32) -> i32;
        fn mount(src: *const std::ffi::c_char, target: *const std::ffi::c_char, fstype: *const std::ffi::c_char, flags: u64, data: *const u8) -> i32;
        fn prctl(option: i32, arg2: u64, arg3: u64, arg4: u64, arg5: u64) -> i32;
        fn getuid() -> u32;
        fn getgid() -> u32;
        fn syscall(n: i64, ...) -> i64;
    }

    /// `struct mount_attr` for mount_setattr(2) (Linux 5.12+).
    #[repr(C)]
    struct MountAttr { attr_set: u64, attr_clr: u64, propagation: u64, userns_fd: u64 }
    const SYS_MOUNT_SETATTR: i64 = 442; // same number on x86_64 and aarch64 (generic table)
    const AT_FDCWD: i64 = -100;
    const AT_RECURSIVE: u64 = 0x8000;
    const MOUNT_ATTR_RDONLY: u64 = 1;
    const ENOSYS: i32 = 38;

    /// Sets (or clears) read-only on `path`'s mount, recursively if asked. Setting read-only is
    /// never refused by the kernel's locked-flag rules, which only forbid *clearing* flags.
    fn set_readonly(path: &str, recursive: bool, on: bool) -> Result<(), i32> {
        let p = c(path).map_err(|_| 22)?;
        let attr = MountAttr {
            attr_set: if on { MOUNT_ATTR_RDONLY } else { 0 },
            attr_clr: if on { 0 } else { MOUNT_ATTR_RDONLY },
            propagation: 0, userns_fd: 0,
        };
        let flags = if recursive { AT_RECURSIVE } else { 0 };
        let r = unsafe { syscall(SYS_MOUNT_SETATTR, AT_FDCWD, p.as_ptr(), flags,
                                 &attr as *const MountAttr, std::mem::size_of::<MountAttr>()) };
        if r == 0 { Ok(()) } else { Err(std::io::Error::last_os_error().raw_os_error().unwrap_or(0)) }
    }

    const CLONE_NEWNS: i32 = 0x0002_0000;
    const CLONE_NEWUSER: i32 = 0x1000_0000;
    const CLONE_NEWPID: i32 = 0x2000_0000;
    const CLONE_NEWNET: i32 = 0x4000_0000;
    const MS_RDONLY: u64 = 1;
    const MS_NOSUID: u64 = 2;
    const MS_NODEV: u64 = 4;
    const MS_NOEXEC: u64 = 8;
    const MS_REMOUNT: u64 = 32;
    const MS_NOATIME: u64 = 1024;
    const MS_NODIRATIME: u64 = 2048;
    const MS_BIND: u64 = 4096;
    const MS_REC: u64 = 16384;
    const MS_PRIVATE: u64 = 1 << 18;
    const MS_RELATIME: u64 = 1 << 21;
    const MS_STRICTATIME: u64 = 1 << 24;
    const PR_SET_PDEATHSIG: i32 = 1;
    const PR_SET_NO_NEW_PRIVS: i32 = 38;
    const SIGKILL: u64 = 9;
    const PR_CAPBSET_DROP: i32 = 24;
    /// Inner uid/gid: non-zero, so execve drops all capabilities in the new user namespace.
    const INNER_ID: u32 = 1000;

    fn err(what: &str) -> String {
        format!("{what}: {}", std::io::Error::last_os_error())
    }

    fn c(s: &str) -> Result<CString, String> {
        CString::new(s).map_err(|_| format!("path with NUL: {s}"))
    }

    fn do_mount(src: Option<&str>, target: &str, flags: u64) -> Result<(), String> {
        let s = src.map(c).transpose()?;
        let t = c(target)?;
        let sp = s.as_ref().map(|x| x.as_ptr()).unwrap_or(std::ptr::null());
        let r = unsafe { mount(sp, t.as_ptr(), std::ptr::null(), flags, std::ptr::null()) };
        if r != 0 { Err(err(&format!("mount {target}"))) } else { Ok(()) }
    }

    /// mountinfo escapes space, tab, newline and backslash as octal.
    fn unescape(s: &str) -> String {
        let b = s.as_bytes();
        let mut out = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'\\' && i + 3 < b.len() {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 4], 8) { out.push(v); i += 4; continue; }
            }
            out.push(b[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    /// (mount point, per-mount flags that must be kept on a remount in a user namespace).
    fn mounts() -> Result<Vec<(String, u64)>, String> {
        let text = std::fs::read_to_string("/proc/self/mountinfo").map_err(|e| format!("mountinfo: {e}"))?;
        let mut v = Vec::new();
        for line in text.lines() {
            let f: Vec<&str> = line.split(' ').collect();
            if f.len() < 6 { continue; }
            let mut flags = 0;
            for o in f[5].split(',') {
                flags |= match o {
                    "nosuid" => MS_NOSUID, "nodev" => MS_NODEV, "noexec" => MS_NOEXEC,
                    "noatime" => MS_NOATIME, "nodiratime" => MS_NODIRATIME,
                    "relatime" => MS_RELATIME, "strictatime" => MS_STRICTATIME, _ => 0,
                };
            }
            v.push((unescape(f[4]), flags));
        }
        Ok(v)
    }

    fn setup(scratch: &str) -> Result<(), String> {
        if std::env::var_os("TAZUP_JAIL_FORCE_SETUP_FAIL").is_some() {
            return Err("forced setup failure (test hook)".into());
        }
        let (uid, gid) = unsafe { (getuid(), getgid()) };
        if unsafe { unshare(CLONE_NEWUSER | CLONE_NEWNS | CLONE_NEWNET | CLONE_NEWPID) } != 0 {
            return Err(err("unshare"));
        }
        std::fs::write("/proc/self/setgroups", "deny").map_err(|e| format!("setgroups: {e}"))?;
        std::fs::write("/proc/self/uid_map", format!("{INNER_ID} {uid} 1")).map_err(|e| format!("uid_map: {e}"))?;
        std::fs::write("/proc/self/gid_map", format!("{INNER_ID} {gid} 1")).map_err(|e| format!("gid_map: {e}"))?;
        do_mount(None, "/", MS_REC | MS_PRIVATE)?;
        if std::env::var_os("TAZUP_JAIL_LEGACY_REMOUNT").is_none() {
            // Primary path: one recursive call makes the whole tree read-only, then the scratch
            // dir gets its own bind mount with read-only cleared on that mount alone.
            match set_readonly("/", true, true) {
                Ok(()) => {
                    do_mount(Some(scratch), scratch, MS_BIND)?;
                    set_readonly(scratch, false, false)
                        .map_err(|e| format!("mount_setattr rw {scratch}: errno {e}"))?;
                    return Ok(());
                }
                Err(ENOSYS) => {} // kernel < 5.12: fall through to the per-mount loop
                Err(e) => return Err(format!("mount_setattr ro / (recursive): errno {e}")),
            }
        }
        // Fallback (kernel < 5.12): remount each mount read-only, keeping its locked flags.
        do_mount(Some(scratch), scratch, MS_BIND)?;
        let prefix = format!("{}/", scratch.trim_end_matches('/'));
        for (mp, keep) in mounts()? {
            if mp == scratch || mp.starts_with(&prefix) { continue; }
            // A remount error on a reachable path fails closed (and names the mount).
            if let Err(e) = do_mount(None, &mp, MS_BIND | MS_REMOUNT | MS_RDONLY | keep) {
                if std::path::Path::new(&mp).exists() { return Err(e); }
            }
        }
        Ok(())
    }

    pub fn main() -> i32 {
        let mut args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().map(|a| a == "--").unwrap_or(false) { args.remove(0); }
        if args.is_empty() { eprintln!("usage: tazup-jail [--] <program> [args...]"); return 2; }
        let scratch = match std::env::current_dir().ok().and_then(|p| p.canonicalize().ok()) {
            Some(p) => p.display().to_string(),
            None => { eprintln!("tazup-jail: no scratch dir"); return 125; }
        };
        if scratch == "/" { eprintln!("tazup-jail: refusing / as scratch"); return 125; }
        if let Err(e) = setup(&scratch) {
            eprintln!("tazup-jail: setup failed, not running the program: {e}");
            return 125;
        }
        let mut cmd = Command::new(&args[0]);
        cmd.args(&args[1..]).current_dir(&scratch);
        unsafe {
            cmd.pre_exec(|| {
                // pid 1 of the new pid namespace: a fresh, read-only /proc that shows only it.
                let (p, t) = (b"proc\0", b"/proc\0");
                if mount(p.as_ptr() as _, t.as_ptr() as _, p.as_ptr() as _,
                         MS_RDONLY | MS_NOSUID | MS_NODEV | MS_NOEXEC, std::ptr::null()) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                // Empty the capability bounding set (belt and braces with the non-root uid).
                for cap in 0..64u64 {
                    if prctl(PR_CAPBSET_DROP, cap, 0, 0, 0) != 0 && cap < 41 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                if prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 || prctl(PR_SET_PDEATHSIG, SIGKILL, 0, 0, 0) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        match cmd.status() {
            Ok(s) => s.code().unwrap_or(128 + 9),
            Err(e) => { eprintln!("tazup-jail: exec failed: {e}"); 125 }
        }
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    std::process::exit(jail::main());
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("tazup-jail: Linux only; refusing to run unsandboxed");
        std::process::exit(125);
    }
}
