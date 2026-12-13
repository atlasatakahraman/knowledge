//! The plumbing every hook verb shares, ported from brain-lib.mjs (Stage 6): local time and the
//! rollover, child processes with a timeout, detached re-runs of this binary, locks, the failure
//! records, the flush watermarks, the hook event log and the decision ledger. State keeps the paths
//! and formats the bun hooks used, so both can run side by side until the Arch pass.
use crate::config::Config;
use jiff::Timestamp;
use jiff::ZonedDateTime as Zoned;
use jiff::tz::TimeZone;
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub use crate::config::{DECISIONS, KNOWLEDGE, META, OPS, PLANS, REPOS, SESSIONS};

// ---- time ----------------------------------------------------------------------------------------

/// Now, in milliseconds. `KNOWLEDGE_NOW` pins it (milliseconds, an RFC 3339 instant, or a local
/// civil time like `2026-11-22T04:59`), so the rollover can be checked on both sides of 05:00.
pub fn now_ms() -> i64 {
    if let Ok(v) = std::env::var("KNOWLEDGE_NOW") {
        if let Ok(n) = v.parse::<i64>() {
            return n;
        }
        if let Ok(t) = v.parse::<Timestamp>() {
            return t.as_millisecond();
        }
        if let Ok(dt) = v.parse::<jiff::civil::DateTime>()
            && let Ok(z) = dt.to_zoned_datetime(TimeZone::system())
        {
            return z.timestamp().as_millisecond();
        }
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// An instant in the system's time zone: what JavaScript's local `Date` getters read.
pub fn local(ms: i64) -> Zoned {
    Timestamp::from_millisecond(ms)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned_datetime(TimeZone::system())
}

/// The logical day an instant belongs to: the rollover hour (05:00 by default) is subtracted, so a
/// 02:00 session is still yesterday's. brain-lib's logicalDate().
pub fn logical(cfg: &Config, ms: i64) -> Zoned {
    local(ms - cfg.rollover * 3_600_000)
}

pub fn ymd(z: &Zoned) -> String {
    format!("{:04}-{:02}-{:02}", z.year(), z.month(), z.day())
}

pub fn ym(z: &Zoned) -> String {
    format!("{:04}-{:02}", z.year(), z.month())
}

pub fn hm(z: &Zoned) -> String {
    format!("{:02}:{:02}", z.hour(), z.minute())
}

/// JavaScript's `toISOString()`: UTC, always three decimals.
pub fn iso(ms: i64) -> String {
    let z = Timestamp::from_millisecond(ms)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned_datetime(TimeZone::UTC);
    format!(
        "{}T{:02}:{:02}:{:02}.{:03}Z",
        ymd(&z),
        z.hour(),
        z.minute(),
        z.second(),
        z.subsec_nanosecond() / 1_000_000
    )
}

/// An ISO-8601 instant (a transcript's `timestamp`, a commit's `%cI`) in milliseconds.
pub fn parse_ms(s: &str) -> Option<i64> {
    s.parse::<Timestamp>().ok().map(|t| t.as_millisecond())
}

/// The daily note an instant belongs to: `30-Sessions/YYYY/MM/YYYY-MM-DD.md` on its logical day.
pub fn note_path(cfg: &Config, ms: i64) -> PathBuf {
    let d = logical(cfg, ms);
    cfg.vault
        .join(SESSIONS)
        .join(format!("{:04}", d.year()))
        .join(format!("{:02}", d.month()))
        .join(format!("{}.md", ymd(&d)))
}

/// A daily note's file name, `YYYY-MM-DD.md`, as `note_path` writes it.
pub fn is_log_name(f: &str) -> bool {
    let b = f.as_bytes();
    f.len() == 13
        && f.ends_with(".md")
        && b[..10].iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// Append a block to the daily note, creating it with its frontmatter first. A script write fires
/// no reindex hook, so the note is reindexed here, or `find` misses today's log and the doctor's
/// `vault-index` reads it `stale` 10 minutes later (2026-11-24). Only an index that exists: a
/// fixture with none gets no half-built one.
pub fn append_note(cfg: &Config, file: &Path, ms: i64, block: &str) -> std::io::Result<()> {
    if !file.exists() {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let stamp = ymd(&logical(cfg, ms));
        fs::write(
            file,
            format!(
                "---\ntype: session\nproject: knowledge\ntags: [session, log]\ncreated: {stamp}\nupdated: {stamp}\nstatus: active\n---\n\n# {stamp}\n\nAuto-captured. Write the real log with `/knowledge-log`.\n\n## Sessions\n\n"
            ),
        )?;
    }
    fs::OpenOptions::new()
        .append(true)
        .open(file)?
        .write_all(block.as_bytes())?;
    if cfg.db.exists()
        && let Some(rel) = cfg.rel_of(file)
        && let Ok(mut conn) = crate::index::open_rw(cfg)
    {
        let _ = crate::index::one(&mut conn, cfg, &rel);
        let _ = crate::hubs::link(cfg, &mut conn, &rel);
    }
    Ok(())
}

// ---- paths ---------------------------------------------------------------------------------------

pub fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_default()
}

/// `~/.claude/hooks`: the skeleton's hooks folder, linked. Its `.state` held the hook state until
/// Stage 9.
pub fn hooks_dir() -> PathBuf {
    home().join(".claude").join("hooks")
}

/// `<home>/state`: the flush watermarks, the exports, the locks and the sweep day. It sat in
/// `~/.claude/hooks/.state`, inside the checkout through that link, which Stage 9 removes. The home
/// is the one `config::load` gives (KNOWLEDGE_HOME, else the config's folder), found without
/// reading the config, since a hook needs its locks before any config error is reported. With
/// either override set the old folder stays where it is: move it by hand into `<home>/state`.
pub fn state_dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let set = |k| std::env::var_os(k).filter(|v| !v.is_empty());
        let home = set("KNOWLEDGE_HOME").map(PathBuf::from).unwrap_or_else(|| {
            let c = crate::config::config_path();
            c.parent().map(Path::to_path_buf).unwrap_or_default()
        });
        let dir = home.join("state");
        // The old folder is the user's, under their real `~`, so only the default install takes
        // it. An override points at another home (the stage checks' fixtures, a second vault):
        // moving there would hand this user's live watermarks to it (S9.2: a fixture took them).
        if set("KNOWLEDGE_HOME").is_none() && set("KNOWLEDGE_CONFIG").is_none() {
            move_old_state(&hooks_dir().join(".state"), &dir);
        }
        dir
    })
    .clone()
}

/// The one-time move: each entry of the old folder, one rename each, so a crash leaves every
/// entry whole in one place or the other. A name already in the new folder is never overwritten,
/// so a second run moves nothing. Locks are left: they belong to a running process. Across file
/// systems a file is copied under a temporary name and renamed into place, so a half-copied
/// watermark file never takes the name; a folder (`exports/`, rebuilt per session) stays.
fn move_old_state(old: &Path, new: &Path) {
    let Ok(rd) = fs::read_dir(old) else { return };
    let _ = fs::create_dir_all(new);
    for e in rd.flatten() {
        let name = e.file_name();
        let shown = name.to_string_lossy().into_owned();
        if shown.ends_with(".lock") || new.join(&name).exists() {
            continue;
        }
        let (from, to) = (e.path(), new.join(&name));
        if fs::rename(&from, &to).is_ok() || !e.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let tmp = new.join(format!("{shown}.moving"));
        if fs::copy(&from, &tmp).is_ok() && fs::rename(&tmp, &to).is_ok() {
            let _ = fs::remove_file(&from);
        } else {
            let _ = fs::remove_file(&tmp);
        }
    }
    // Only when empty: a lock or an unmovable folder keeps it.
    let _ = fs::remove_dir(old);
}

pub fn events_file(cfg: &Config) -> PathBuf {
    cfg.vault.join(OPS).join("hook-events.jsonl")
}

pub fn ledger_file(cfg: &Config) -> PathBuf {
    cfg.vault.join(OPS).join("decisions.jsonl")
}

/// A path as the bun hooks printed it: `path.join` on Windows writes `\`.
pub fn native(p: &Path) -> String {
    let s = p.to_string_lossy();
    if cfg!(windows) {
        s.replace('/', "\\")
    } else {
        s.into_owned()
    }
}

/// Session ids are UUIDs, or opencode's `ses_<base62>`: anything else is dropped before an id
/// names a file or an argument.
pub fn clean_sid(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

// ---- JSON that keeps its key order ---------------------------------------------------------------
// The state files and the event log are written by both bun and Rust during the cutover, and the
// parity gate compares them byte for byte. serde_json's map sorts keys (insertion order needs the
// indexmap crate), so this small value type keeps them in the order they were read or written.

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(serde_json::Number),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(v) => v.iter().find(|(key, _)| key == k).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn i64(&self) -> Option<i64> {
        match self {
            J::Num(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
            _ => None,
        }
    }
    pub fn s(v: impl Into<String>) -> J {
        J::Str(v.into())
    }
    pub fn n(v: i64) -> J {
        J::Num(v.into())
    }
    /// Set `k`, in place when present (JavaScript's `{ ...a, k }` keeps the old position).
    pub fn set(&mut self, k: &str, v: J) {
        if let J::Obj(items) = self {
            match items.iter_mut().find(|(key, _)| key == k) {
                Some(slot) => slot.1 = v,
                None => items.push((k.to_string(), v)),
            }
        }
    }
    pub fn remove(&mut self, k: &str) {
        if let J::Obj(items) = self {
            items.retain(|(key, _)| key != k);
        }
    }
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// `{"k": v, ...}` in the order given.
pub fn obj<const N: usize>(items: [(&str, J); N]) -> J {
    J::Obj(items.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

impl Serialize for J {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            J::Null => s.serialize_unit(),
            J::Bool(b) => s.serialize_bool(*b),
            J::Num(n) => n.serialize(s),
            J::Str(v) => s.serialize_str(v),
            J::Arr(v) => {
                let mut seq = s.serialize_seq(Some(v.len()))?;
                for x in v {
                    seq.serialize_element(x)?;
                }
                seq.end()
            }
            J::Obj(v) => {
                let mut map = s.serialize_map(Some(v.len()))?;
                for (k, x) in v {
                    map.serialize_entry(k, x)?;
                }
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for J {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<J, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = J;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON")
            }
            fn visit_unit<E: de::Error>(self) -> Result<J, E> {
                Ok(J::Null)
            }
            fn visit_none<E: de::Error>(self) -> Result<J, E> {
                Ok(J::Null)
            }
            fn visit_bool<E: de::Error>(self, b: bool) -> Result<J, E> {
                Ok(J::Bool(b))
            }
            fn visit_i64<E: de::Error>(self, n: i64) -> Result<J, E> {
                Ok(J::Num(n.into()))
            }
            fn visit_u64<E: de::Error>(self, n: u64) -> Result<J, E> {
                Ok(J::Num(n.into()))
            }
            fn visit_f64<E: de::Error>(self, n: f64) -> Result<J, E> {
                Ok(serde_json::Number::from_f64(n).map_or(J::Null, J::Num))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<J, E> {
                Ok(J::Str(v.to_string()))
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<J, E> {
                Ok(J::Str(v))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<J, A::Error> {
                let mut v = Vec::new();
                while let Some(x) = a.next_element()? {
                    v.push(x);
                }
                Ok(J::Arr(v))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<J, A::Error> {
                let mut v: Vec<(String, J)> = Vec::new();
                while let Some((k, x)) = a.next_entry::<String, J>()? {
                    // A repeated key keeps its first position and its last value, as JSON.parse does.
                    match v.iter_mut().find(|(key, _)| *key == k) {
                        Some(slot) => slot.1 = x,
                        None => v.push((k, x)),
                    }
                }
                Ok(J::Obj(v))
            }
        }
        d.deserialize_any(V)
    }
}

pub fn read_json(path: &Path) -> Option<J> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// `JSON.stringify(v, null, 1)`: one space per level, as the compile state is written.
pub fn pretty1(v: &J) -> String {
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(
        &mut buf,
        serde_json::ser::PrettyFormatter::with_indent(b" "),
    );
    let _ = v.serialize(&mut ser);
    String::from_utf8(buf).unwrap_or_default()
}

// ---- processes -----------------------------------------------------------------------------------

/// A finished child: its exit, its output, and whether it ran at all.
pub struct Out {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// The program was not found (ENOENT).
    pub missing: bool,
    /// Killed at the timeout.
    pub timed_out: bool,
}

impl Out {
    pub fn ok(&self) -> bool {
        self.code == Some(0)
    }
    pub fn out(&self) -> &str {
        self.stdout.trim()
    }
    pub fn lines(&self) -> Vec<&str> {
        self.stdout.lines().filter(|l| !l.is_empty()).collect()
    }
}

#[cfg(windows)]
pub fn hide(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub fn hide(_: &mut Command) {}

/// PATH with this binary's folder first, or None when the folder is already on it. Harnesses start
/// the binary by its path (Claude Code's `knowledge_bin`, the opencode shim's cargo-bin fallback),
/// from environments whose PATH may lack that folder (systemd --user, the desktop app). Then git's
/// pre-commit hook, a child of a child, refused the records commit for "knowledge is not on PATH"
/// (Arch, 2026-11-25).
fn self_path() -> Option<&'static std::ffi::OsString> {
    static P: std::sync::OnceLock<Option<std::ffi::OsString>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
        let path = std::env::var_os("PATH").unwrap_or_default();
        if std::env::split_paths(&path).any(|p| p == dir) {
            return None;
        }
        std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&path))).ok()
    })
    .as_ref()
}

/// Run a program to its end or its timeout, with no console window. stdout and stderr are read on
/// their own threads, so a chatty child cannot fill a pipe and stall; the wait wakes when both
/// close, so a quick `git` costs no sleep. The child's PATH has this binary's folder.
pub fn run(
    program: &Path,
    args: &[&str],
    cwd: Option<&Path>,
    input: Option<&str>,
    envs: &[(&str, &str)],
    timeout: Duration,
) -> Out {
    let mut c = Command::new(program);
    c.args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    if let Some(p) = self_path() {
        c.env("PATH", p);
    }
    for (k, v) in envs {
        c.env(k, v);
    }
    hide(&mut c);
    let mut child = match c.spawn() {
        Ok(ch) => ch,
        Err(e) => {
            return Out {
                code: None,
                stdout: String::new(),
                stderr: e.to_string(),
                missing: e.kind() == std::io::ErrorKind::NotFound,
                timed_out: false,
            };
        }
    };
    if let (Some(text), Some(mut sin)) = (input, child.stdin.take()) {
        let text = text.to_string();
        std::thread::spawn(move || {
            let _ = sin.write_all(text.as_bytes());
        });
    }
    let (done, closed) = std::sync::mpsc::channel::<()>();
    let pipe = |p: Option<Box<dyn Read + Send>>| {
        let done = done.clone();
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut r) = p {
                let _ = r.read_to_end(&mut buf);
            }
            let _ = done.send(());
            String::from_utf8_lossy(&buf).into_owned()
        })
    };
    let out = pipe(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let err = pipe(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    // Both pipes close when the child exits, so waiting on them wakes at the exit itself. A poll
    // from 1 ms alone overshot each quick `git` by ~1 ms: a records scan's 143 calls took 410 ms
    // to bun's 242 (Arch, 2026-11-25). The poll is left for a child that closed its pipes early.
    let deadline = Instant::now() + timeout;
    for _ in 0..2 {
        if closed
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .is_err()
        {
            break;
        }
    }
    let mut nap = Duration::from_micros(50);
    let (code, timed_out) = loop {
        match child.try_wait() {
            Ok(Some(s)) => break (s.code(), false),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break (None, true);
            }
            Ok(None) => {
                std::thread::sleep(nap);
                nap = (nap * 2).min(Duration::from_millis(10));
            }
            Err(_) => break (None, false),
        }
    };
    Out {
        code,
        stdout: out.join().unwrap_or_default(),
        stderr: err.join().unwrap_or_default(),
        missing: false,
        timed_out,
    }
}

/// `git` in `cwd`, never prompting for credentials.
pub fn git(cwd: &Path, args: &[&str], timeout: Duration) -> Out {
    run(
        Path::new("git"),
        args,
        Some(cwd),
        None,
        &[("GIT_TERMINAL_PROMPT", "0")],
        timeout,
    )
}

/// Whether origin's side since the merge base touches a path that is changed here and not
/// committed: a tracked file, or an untracked one origin adds. Uncommitted changes anywhere else
/// never block a pull. A fast-forward over an overlap is refused by git, but a rebase's
/// autostash pops back into conflict markers (2026-11-25), so both pulls ask this first. Checked
/// by path, not by git's message, which a translated git changes.
pub fn incoming_overlaps(cwd: &Path) -> bool {
    let list = |a: &[&str]| git(cwd, a, Duration::from_secs(8)).stdout;
    let mine = list(&["diff", "--name-only", "--no-renames", "HEAD"])
        + &list(&["ls-files", "--others", "--exclude-standard"]);
    let mine: std::collections::HashSet<&str> = mine.lines().filter(|l| !l.is_empty()).collect();
    !mine.is_empty()
        && list(&["diff", "--name-only", "--no-renames", "HEAD...@{u}"])
            .lines()
            .any(|p| mine.contains(p))
}

/// `git fetch --quiet`, retried once after a second when another process moved a remote ref under
/// it ("cannot lock ref"). Our `pull-<name>` lock only sees our own processes: the desktop app's
/// background fetch of the vault landed in the same second as a session start's (2026-11-25, Arch).
pub fn fetch(cwd: &Path, timeout: Duration) -> Out {
    let f = git(cwd, &["fetch", "--quiet"], timeout);
    if f.ok() || !f.stderr.contains("cannot lock ref") {
        return f;
    }
    std::thread::sleep(Duration::from_secs(1));
    git(cwd, &["fetch", "--quiet"], timeout)
}

/// The first useful line of a failed child, colours stripped: what a failure record says.
pub fn why(o: &Out, last: bool) -> String {
    let text = if !o.stderr.trim().is_empty() {
        o.stderr.clone()
    } else if o.timed_out || o.code.is_none() {
        "timeout".to_string()
    } else {
        String::new()
    };
    let mut clean = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            for d in chars.by_ref() {
                if d == 'm' {
                    break;
                }
            }
            continue;
        }
        clean.push(c);
    }
    let t = clean.trim();
    let line = if last {
        t.lines().last()
    } else {
        t.lines().next()
    };
    line.unwrap_or("").to_string()
}

/// This binary, re-run detached: `knowledge <args>` outlives the hook that started it, with no
/// window and no stdio. `tag` goes in CLAUDE_INVOKED_BY, which every hook verb checks first, so the
/// `claude -p` a child starts cannot re-fire the hooks.
pub fn detach(args: &[String], tag: &str) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut c = Command::new(exe);
    c.args(args)
        .env("CLAUDE_INVOKED_BY", tag)
        .env("KNOWLEDGE_INVOKED_BY", tag)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console, not attached to the hook's console, and out of its Ctrl+C group, so the
        // harness ending the hook does not end the child.
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
        // Else the child inherits the hook's stdout and Claude Code waits for it to end.
        crate::win::stdio_not_inherited();
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Its own process group: a signal to the hook's group does not reach it.
        c.process_group(0);
    }
    let _ = c.spawn();
}

/// True inside a run this engine started (`claude -p`, `codex exec`): every hook verb exits at once
/// there. `KNOWLEDGE_INVOKED_BY` is the harness-neutral name; `CLAUDE_INVOKED_BY` stays for the
/// `claude -p` that the bun hooks started.
pub fn invoked() -> bool {
    ["CLAUDE_INVOKED_BY", "KNOWLEDGE_INVOKED_BY"]
        .iter()
        .any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()))
}

/// A program by its full path, as the shell would find it: a name on PATH (PATHEXT on Windows), or a
/// path.
pub fn which(name: &str) -> Option<PathBuf> {
    let exts: Vec<String> = if cfg!(windows) {
        let mut exts: Vec<String> = std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT".into())
            .split(';')
            .filter(|e| !e.is_empty())
            .map(str::to_lowercase)
            .collect();
        // `sort.exe` is a whole name already.
        let lower = name.to_lowercase();
        if exts.iter().any(|e| lower.ends_with(e)) {
            exts.insert(0, String::new());
        }
        exts
    } else {
        vec![String::new()]
    };
    let found = |base: PathBuf| {
        exts.iter()
            .map(|e| {
                let mut p = base.clone().into_os_string();
                p.push(e);
                PathBuf::from(p)
            })
            .find(|p| runs(p))
            .and_then(|p| std::path::absolute(p).ok())
    };
    if name.contains('/') || (cfg!(windows) && name.contains('\\')) {
        return found(PathBuf::from(name));
    }
    // An empty entry, or `.` as Git Bash hands one on, means the current folder: a `git.exe` in a
    // cloned repository is never the one that is meant.
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|d| d.is_absolute())
        .find_map(|d| found(d.join(name)))
}

/// A file, and on Unix one that may be run: a shell passes over any other.
fn runs(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    p.is_file()
}

/// The knowledge binary the bun hooks would name: $KNOWLEDGE_BIN, else cargo's, else this one.
pub fn knowledge_bin() -> PathBuf {
    let exe = if cfg!(windows) {
        "knowledge.exe"
    } else {
        "knowledge"
    };
    let cargo = std::env::var_os("CARGO_HOME")
        .map_or_else(|| home().join(".cargo"), PathBuf::from)
        .join("bin")
        .join(exe);
    [
        std::env::var_os("KNOWLEDGE_BIN").map(PathBuf::from),
        Some(cargo),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.exists())
    .or_else(|| std::env::current_exe().ok())
    .unwrap_or_else(|| PathBuf::from(exe))
}

/// Bring the vault index level with the disk, detached: for writers that never reach the
/// post-edit hook (a pull, compile's `claude -p`, the commit notes).
pub fn reindex() {
    detach(&["index".to_string()], "knowledge_index");
}

// ---- locks ---------------------------------------------------------------------------------------

/// Run `f` holding an exclusive lock in the state dir; None when another process holds it. The
/// create is the check, so two sessions starting at once cannot both enter. A lock older than
/// `stale_ms` belongs to a dead process and is taken over.
pub fn with_lock<T>(name: &str, stale_ms: i64, f: impl FnOnce() -> T) -> Option<T> {
    let dir = state_dir();
    let _ = fs::create_dir_all(&dir);
    let lock = dir.join(format!("{name}.lock"));
    if !claim(&lock, stale_ms) {
        return None;
    }
    let out = f();
    let _ = fs::remove_file(&lock);
    Some(out)
}

/// Create `lock` exclusively; take it over when older than `stale_ms`.
pub fn claim(lock: &Path, stale_ms: i64) -> bool {
    let create = || {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(lock)
            .is_ok()
    };
    if create() {
        return true;
    }
    let age = fs::metadata(lock)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .map_or(0, |d| d.as_millis() as i64);
    if age < stale_ms {
        return false;
    }
    let _ = fs::remove_file(lock);
    create()
}

// ---- failure records -----------------------------------------------------------------------------

/// Why the last background step failed, by tag; the session start prints each as
/// `!! KNOWLEDGE <TAG> FAILING`. In the temp folder, as brain-lib keeps it.
fn failures_file() -> PathBuf {
    std::env::temp_dir().join("knowledge-failures.json")
}

pub fn failures() -> Vec<(String, J)> {
    match read_json(&failures_file()) {
        Some(J::Obj(v)) => v,
        _ => Vec::new(),
    }
}

pub fn record_failure(tag: &str, reason: &str) {
    let mut all = J::Obj(failures());
    all.set(tag, obj([("at", J::n(now_ms())), ("reason", J::s(reason))]));
    let _ = fs::write(failures_file(), all.text());
}

pub fn clear_failure(tag: &str) {
    let mut all = failures();
    let n = all.len();
    all.retain(|(k, _)| k != tag);
    if all.len() != n {
        let _ = fs::write(failures_file(), J::Obj(all).text());
    }
}

/// The error event a JSON-lines runner printed to stdout: opencode's `{"type":"error","error":
/// {"message"}}`, Codex's `{"type":"error","message"}` or `turn.failed`'s `error.message`. It comes
/// after a `step_start`, so the first line named nothing, and "Free usage limit reached" was lost
/// (opencode 2.4.1, Arch, 2026-11-25).
fn json_error(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l.trim()).ok())
        .filter_map(|v| {
            let e = &v["error"];
            e["message"]
                .as_str()
                .or(e.as_str())
                .or((v["type"] == "error")
                    .then(|| v["message"].as_str())
                    .flatten())
                .map(str::to_string)
        })
        .next_back()
}

/// The reason a `claude -p` failed: a JSON-lines runner's error event; else the first line of
/// stdout, where Claude Code says why it stopped (a limit, a login, a model); else of stderr, hook
/// chatter and notices skipped; else `message`, the error's own first line. Stderr came first until
/// a `Warning:` line that every run prints named a usage limit's failure (2.1.341, 2026-12-12).
pub fn claude_reason(o: &Out, message: &str) -> String {
    if let Some(e) = json_error(&o.stdout) {
        return e;
    }
    let said = o.stdout.lines().filter(|l| !l.trim().starts_with('{'));
    said.chain(o.stderr.lines())
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.contains("hook [") && !l.starts_with("Warning:"))
        .unwrap_or(message)
        .to_string()
}

// ---- the event log -------------------------------------------------------------------------------

/// One JSON line per capture and per flush outcome, so a missing note can be traced to the layer
/// that dropped it. `ts` first, then the fields in the order given.
pub fn log_event(cfg: &Config, mut fields: Vec<(String, J)>) {
    fields.insert(0, ("ts".to_string(), J::s(iso(now_ms()))));
    let line = format!("{}\n", J::Obj(fields).text());
    if let Ok(mut f) = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(events_file(cfg))
    {
        let _ = f.write_all(line.as_bytes());
    }
}

/// `ev!("hook" => J::s("flush"), ...)` builds the field list for log_event.
#[macro_export]
macro_rules! ev {
    ($($k:expr => $v:expr),* $(,)?) => { vec![$(($k.to_string(), $v)),*] };
}

// ---- watermarks ----------------------------------------------------------------------------------

fn watermarks_file() -> PathBuf {
    state_dir().join("flush-watermarks.json")
}

/// `{ sid: { events, turns, triedAt, flushedAt } }`: how far each session has been flushed.
pub fn watermark(sid: &str) -> J {
    match read_json(&watermarks_file()) {
        Some(all) => all.get(sid).cloned().unwrap_or(J::Obj(Vec::new())),
        None => J::Obj(Vec::new()),
    }
}

/// Merge `patch` into one session's mark; sessions untouched for 30 days are pruned.
pub fn write_watermark(sid: &str, patch: Vec<(String, J)>) {
    let _ = fs::create_dir_all(state_dir());
    let mut all = match read_json(&watermarks_file()) {
        Some(j @ J::Obj(_)) => j,
        _ => J::Obj(Vec::new()),
    };
    let mut mark = all.get(sid).cloned().unwrap_or(J::Obj(Vec::new()));
    for (k, v) in patch {
        mark.set(&k, v);
    }
    all.set(sid, mark);
    let cutoff = now_ms() - 30 * 86_400_000;
    if let J::Obj(items) = &mut all {
        items.retain(|(_, v)| {
            v.get("triedAt")
                .or_else(|| v.get("flushedAt"))
                .and_then(J::i64)
                .unwrap_or(0)
                >= cutoff
        });
    }
    let _ = fs::write(watermarks_file(), all.text());
}

// ---- transcripts ---------------------------------------------------------------------------------

/// A session's transcript: the payload's path when it exists, else
/// `~/.claude/projects/<slug>/<sid>.jsonl` (the payload's path is sometimes absent or stale), else
/// Codex's rollout under `~/.codex/sessions/`.
pub fn resolve_transcript(sid: &str, given: Option<&str>) -> Option<PathBuf> {
    if let Some(g) = given.filter(|g| !g.is_empty())
        && Path::new(g).exists()
    {
        return Some(PathBuf::from(g));
    }
    let sid = clean_sid(sid);
    if sid.is_empty() {
        return None;
    }
    let root = home().join(".claude").join("projects");
    fs::read_dir(root)
        .ok()
        .and_then(|rd| {
            rd.flatten().find_map(|d| {
                let f = d.path().join(format!("{sid}.jsonl"));
                (d.file_type().is_ok_and(|t| t.is_dir()) && f.exists()).then_some(f)
            })
        })
        .or_else(|| codex_rollout(&home().join(".codex").join("sessions"), &sid, 3))
}

/// The rollout `sessions/YYYY/MM/DD/rollout-<ts>-<sid>.jsonl` for a session, `depth` folders down.
fn codex_rollout(dir: &Path, sid: &str, depth: u8) -> Option<PathBuf> {
    let suffix = format!("-{sid}.jsonl");
    for e in fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if depth > 0 && p.is_dir() {
            if let Some(f) = codex_rollout(&p, sid, depth - 1) {
                return Some(f);
            }
        } else {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with("rollout-") && name.ends_with(&suffix) {
                return Some(p);
            }
        }
    }
    None
}

// ---- the decision ledger -------------------------------------------------------------------------

pub fn ledger_read(cfg: &Config) -> Vec<J> {
    fs::read_to_string(ledger_file(cfg))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Run `f` while holding the ledger's lock: a flush's append and a promote's rewrite take turns, so
/// a rewrite cannot drop a line appended while it ran (brain-lib's ponytail, closed). Waits up to
/// 2 s; a lock older than 10 s is a dead process's. None when it never came free.
pub fn ledger_locked<T>(f: impl FnOnce() -> T) -> Option<T> {
    let mut f = Some(f);
    for _ in 0..40 {
        if let Some(out) = with_lock("ledger", 10_000, || f.take().map(|f| f())) {
            return out;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

/// Append the entries whose `src` is not in the ledger yet; how many went in. A captured decision
/// is never dropped: when the lock never comes free, the append runs without it.
pub fn ledger_add(cfg: &Config, entries: Vec<J>) -> usize {
    let mut entries = Some(entries);
    ledger_locked(|| ledger_append(cfg, entries.take().unwrap_or_default()))
        .unwrap_or_else(|| ledger_append(cfg, entries.take().unwrap_or_default()))
}

fn ledger_append(cfg: &Config, entries: Vec<J>) -> usize {
    let seen: std::collections::HashSet<String> = ledger_read(cfg)
        .iter()
        .filter_map(|e| e.get("src").and_then(J::str).map(str::to_string))
        .collect();
    let ts = iso(now_ms());
    let mut out = String::new();
    let mut n = 0;
    for e in entries {
        let Some(src) = e.get("src").and_then(J::str) else {
            continue;
        };
        if seen.contains(src) {
            continue;
        }
        let J::Obj(fields) = e else { continue };
        let mut line = vec![
            ("ts".to_string(), J::s(&ts)),
            ("promoted".to_string(), J::Null),
        ];
        let mut line_obj = J::Obj(std::mem::take(&mut line));
        for (k, v) in fields {
            line_obj.set(&k, v);
        }
        out.push_str(&line_obj.text());
        out.push('\n');
        n += 1;
    }
    if n > 0
        && let Ok(mut f) = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(ledger_file(cfg))
    {
        let _ = f.write_all(out.as_bytes());
    }
    n
}

/// The file's text, or "" when unreadable.
pub fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}
