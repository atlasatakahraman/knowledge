//! Which files there are. A checkout's come from git's index, read without starting git: the code
//! map's file set and the search verbs'. Anything else is walked, across every core.
use crate::glob::Globs;
use crate::state::J;
use crate::{Args, Fault, config, state, vault};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// One path the index lists, relative to the checkout's top, forward slashes.
pub struct Tracked {
    pub path: String,
    /// False for a symlink or a submodule.
    pub regular: bool,
}

/// git's offset varint (index v4's prefix length): returns the value and the bytes it took.
fn varint(b: &[u8]) -> Option<(usize, usize)> {
    let mut i = 0;
    let mut c = *b.first()?;
    let mut v = usize::from(c & 127);
    while c & 128 != 0 {
        i += 1;
        if i > 8 {
            return None;
        }
        c = *b.get(i)?;
        v = ((v + 1) << 7) | usize::from(c & 127);
    }
    Some((v, i + 1))
}

/// The paths `git ls-files` lists, read straight from `.git/index` (gitformat-index, v2 to v4). A
/// git spawn alone costs ~60 ms on Windows, over the 50 ms bar for a whole refresh (S8.6), and
/// this is one file read. `None` for what it does not read, and the caller asks git: a `.git`
/// file (a worktree, a submodule), an object format other than SHA-1, a split or sparse index.
pub fn index(root: &Path) -> Option<Vec<Tracked>> {
    let git = root.join(".git");
    if !git.is_dir()
        || fs::read_to_string(git.join("config"))
            .ok()?
            .to_ascii_lowercase()
            .contains("objectformat")
    {
        return None;
    }
    let b = match fs::read(git.join("index")) {
        Ok(b) => b,
        // A repo nothing was ever added to has no index: git lists nothing.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let be32 = |i: usize| -> Option<usize> {
        let s: [u8; 4] = b.get(i..i + 4)?.try_into().ok()?;
        usize::try_from(u32::from_be_bytes(s)).ok()
    };
    let version = be32(4)?;
    if b.get(..4)? != b"DIRC" || !(2..=4).contains(&version) {
        return None;
    }
    // An entry takes 63 bytes at least, so a broken count cannot reserve more than the file holds.
    let count = be32(8)?;
    let mut list: Vec<Tracked> = Vec::with_capacity(count.min(b.len() / 63));
    let mut prev: Vec<u8> = Vec::new();
    let mut at = 12;
    for _ in 0..count {
        let start = at;
        let kind = be32(at + 24)? & 0o170000;
        // A sparse index's directory entry stands for files it does not list.
        if kind == 0o040000 {
            return None;
        }
        let flags: [u8; 2] = b.get(at + 60..at + 62)?.try_into().ok()?;
        at += 62;
        if version >= 3 && u16::from_be_bytes(flags) & 0x4000 != 0 {
            at += 2;
        }
        let strip = if version == 4 {
            let (n, len) = varint(b.get(at..)?)?;
            at += len;
            n
        } else {
            prev.len()
        };
        let end = at + b.get(at..)?.iter().position(|&c| c == 0)?;
        prev.truncate(prev.len().checked_sub(strip)?);
        prev.extend_from_slice(&b[at..end]);
        // v2 and v3 pad an entry with 1 to 8 NULs to a multiple of 8 bytes; v4 has the one NUL.
        at = if version == 4 {
            end + 1
        } else {
            start + (end - start + 8) / 8 * 8
        };
        push(&mut list, &prev, kind == 0o100000);
    }
    // Extensions, up to the trailing 20-byte checksum. A split index keeps entries elsewhere.
    while at + 8 <= b.len().saturating_sub(20) {
        if matches!(b.get(at..at + 4)?, b"link" | b"sdir") {
            return None;
        }
        at += 8 + be32(at + 4)?;
    }
    Some(list)
}

/// A conflicted path has an entry per stage, one after another: it is listed once.
fn push(list: &mut Vec<Tracked>, path: &[u8], regular: bool) {
    let path = String::from_utf8_lossy(path);
    if list.last().map(|t| t.path.as_str()) != Some(&*path) {
        list.push(Tracked {
            path: path.into_owned(),
            regular,
        });
    }
}

/// What the checkout at `root` tracks: the index, or git itself for what `index` does not read.
pub fn tracked(root: &Path) -> Result<Vec<Tracked>, Fault> {
    index(root).map_or_else(|| listed(root), Ok)
}

/// `git ls-files`. A checkout's own config can name a program for git to start (`core.fsmonitor`):
/// listing files must never run it.
pub fn listed(root: &Path) -> Result<Vec<Tracked>, Fault> {
    let out = state::git(
        root,
        &["-c", "core.fsmonitor=false", "ls-files", "-z", "--stage"],
        Duration::from_secs(30),
    );
    if !out.ok() {
        return Err(Fault::Config(format!(
            "{}: {}",
            root.display(),
            state::why(&out, false)
        )));
    }
    let mut list = Vec::new();
    for entry in out.stdout.split('\0') {
        // `<mode> <object> <stage>\t<path>`
        if let Some((head, path)) = entry.split_once('\t') {
            push(&mut list, path.as_bytes(), head.starts_with("100"));
        }
    }
    Ok(list)
}

// ---- what a search reads -------------------------------------------------------------------------

/// Folders a walk leaves out unless asked for every file (spec D2).
const SKIP: [&str; 4] = ["node_modules", "target", ".next", "dist"];
/// A folder with more files shares the rest out, so one huge folder cannot hold a single thread.
const BATCH: usize = 256;

/// One file to visit.
#[derive(Clone)]
pub struct Item {
    /// As the user named it: the named folder, then the path under it.
    pub path: String,
    pub size: u64,
    /// Nanoseconds since 1970, as the indexes keep it.
    pub mtime: i64,
    /// Named as an argument, not found in a folder.
    pub named: bool,
    /// Which argument it was found through.
    pub from: usize,
}

/// What a search could not do, for stderr: an empty answer must never hide it.
#[derive(Default)]
pub struct Notes {
    closed: Mutex<Vec<String>>,
    /// Folders a walk left out (`SKIP`).
    skipped: Mutex<Vec<String>>,
    said: Mutex<Vec<String>>,
    /// A checkout's tracked files were the ones looked at, so an untracked one was not.
    tracked: AtomicBool,
}

impl Notes {
    /// What a listing verb says on stderr after its answer, `found` or not.
    pub fn print(&self, found: bool) {
        let mut said = std::mem::take(&mut *self.said.lock().unwrap());
        said.sort_unstable();
        said.dedup();
        for line in said {
            eprintln!("{}", safe(&line));
        }
        some("could not be opened", &mut self.closed.lock().unwrap());
        some(
            "left out (--all or its own name takes it in)",
            &mut self.skipped.lock().unwrap(),
        );
        if !found && self.tracked.load(Ordering::Relaxed) {
            eprintln!(
                "nothing in the tracked files; --all searches untracked and ignored ones too"
            );
        }
    }

    pub fn closed(&self, path: &str, e: &std::io::Error) {
        // Deleted since it was listed: nothing was missed.
        if e.kind() != std::io::ErrorKind::NotFound || path.contains('\u{FFFD}') {
            self.closed.lock().unwrap().push(path.to_string());
        }
    }

    fn say(&self, line: String) {
        self.said.lock().unwrap().push(line);
    }
}

/// `3 could not be opened: a, b, c` on stderr, the first few by name.
pub fn some(what: &str, paths: &mut [String]) {
    const NAMED: usize = 3;
    if paths.is_empty() {
        return;
    }
    paths.sort_unstable();
    let names: Vec<String> = paths.iter().take(NAMED).map(|p| safe(p)).collect();
    let more = if paths.len() > NAMED { ", …" } else { "" };
    eprintln!("{} {what}: {}{more}", paths.len(), names.join(", "));
}

/// How much of a file says whether it is text.
pub const HEAD: usize = 8192;

/// A NUL in the first bytes makes a file binary, as git and rg have it. `piece` starts at byte `at`.
pub fn binary(at: usize, piece: &[u8]) -> bool {
    at < HEAD && memchr::memchr(0, &piece[..piece.len().min(HEAD - at)]).is_some()
}

/// Text from a file or a file's name, safe on a terminal: a control character other than a tab
/// prints as `U+FFFD`, so a file in a cloned repository cannot send an escape or fake a line.
pub fn safe(s: &str) -> String {
    s.replace(|c: char| c.is_control() && c != '\t', "\u{FFFD}")
}

/// A listing's `--limit`: 200 lines unless given, 0 for all.
pub fn limit(args: &Args) -> Result<usize, Fault> {
    Ok(match args.num("limit", 200)? {
        0 => usize::MAX,
        n => n,
    })
}

/// One JSON value and a newline. JSON escapes the control characters below a space; the others
/// (DEL, and the 8-bit escapes a terminal may obey) are escaped here.
pub fn json(v: J) -> String {
    let mut out = String::new();
    for c in v.text().chars() {
        match c {
            '\u{7f}'..='\u{9f}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('\n');
    out
}

/// What was named on the command line, by its place there.
#[derive(Default)]
struct Named {
    /// How its files' paths start: `src/`, or nothing for the current folder.
    prefix: String,
    /// Walked whole: `--all`, or a folder that is, or is inside, one a walk leaves out.
    whole: bool,
    /// Other named folders inside this one, and named files, as paths from here are shown.
    folders: Vec<String>,
    files: HashSet<String>,
}

impl Named {
    /// Whether a file found through this folder is taken here. The globs are matched from the folder
    /// that was named, so a file in two of them is left to the inner one only if that takes it.
    fn takes(&self, path: &str, globs: &Globs) -> bool {
        globs.keeps(&path[self.prefix.len()..])
            && !self
                .folders
                .iter()
                .any(|f| inside(path, f).is_some_and(|rest| globs.keeps(rest)))
            && (self.files.is_empty() || !self.files.contains(&*fold(path)))
    }
}

/// Where a name's case says nothing, a path in one case.
fn fold(path: &str) -> Cow<'_, str> {
    if cfg!(any(windows, target_os = "macos")) {
        Cow::Owned(path.to_ascii_lowercase())
    } else {
        Cow::Borrowed(path)
    }
}

/// The path from `folder` (`/` at its end) on, when it is in there.
fn inside<'a>(path: &'a str, folder: &str) -> Option<&'a str> {
    let (head, rest) = path.split_at_checked(folder.len())?;
    let same = if cfg!(any(windows, target_os = "macos")) {
        head.eq_ignore_ascii_case(folder)
    } else {
        head == folder
    };
    same.then_some(rest)
}

/// Visit every file the named paths hold (the current folder when none is), each thread gathering
/// into its own `A`. A folder in a checkout gives its tracked files; one with none, one outside a
/// checkout, and everything under `all` is walked. A path that does not exist is a fault, before
/// anything is read. A file is visited once however many of the paths hold it, or with `apart` once
/// for each.
pub fn each<A: Send>(
    args: &[String],
    all: bool,
    apart: bool,
    globs: &Globs,
    notes: &Notes,
    make: &(impl Fn() -> A + Sync),
    visit: &(impl Fn(&Item, &mut A) + Sync),
) -> Result<Vec<A>, Fault> {
    let here = [".".to_string()];
    let args = if args.is_empty() { &here } else { args };
    let mut named = Vec::new();
    let mut listed = Vec::new();
    let mut walks = Vec::new();
    let mut read: HashMap<PathBuf, Vec<Tracked>> = HashMap::new();
    let metas = args
        .iter()
        .map(|a| fs::metadata(a).map_err(|e| Fault::io(Path::new(a), e)))
        .collect::<Result<Vec<_>, _>>()?;
    let places = places(args, &metas);
    let mut from_args: Vec<Named> = args.iter().map(|_| Named::default()).collect();
    let mut seen = HashSet::new();
    for (from, (arg, meta)) in args.iter().zip(&metas).enumerate() {
        let path = Path::new(arg);
        let place = &places[from];
        if !apart && !seen.insert(fold(&place.to_string_lossy()).into_owned()) {
            continue;
        }
        let shown = if cfg!(windows) {
            arg.replace('\\', "/")
        } else {
            arg.clone()
        };
        if !meta.is_dir() {
            if globs.keeps(shown.rsplit('/').next().unwrap_or(&shown)) {
                named.push(Item {
                    path: shown,
                    size: meta.len(),
                    mtime: vault::mtime(meta),
                    named: true,
                    from,
                });
            }
            continue;
        }
        let prefix = match shown.trim_end_matches('/') {
            "." => String::new(),
            s => format!("{s}/"),
        };
        let home = if all { None } else { checkout(place) };
        // In a checkout, by its own folders: one kept under a `dist` is like any other.
        let part = home
            .as_ref()
            .and_then(|(root, _)| place.strip_prefix(root).ok())
            .unwrap_or(place);
        let mut it = Named {
            whole: all || part.iter().any(|c| SKIP.iter().any(|s| c == *s)),
            prefix,
            ..Named::default()
        };
        if !apart {
            for (other, meta) in places.iter().zip(&metas).filter(|(p, _)| *p != place) {
                let Ok(rest) = other.strip_prefix(place) else {
                    continue;
                };
                let rest = format!("{}{}", it.prefix, rest.to_string_lossy());
                let rest = if cfg!(windows) {
                    rest.replace('\\', "/")
                } else {
                    rest
                };
                if meta.is_dir() {
                    it.folders.push(rest + "/");
                } else if globs.keeps(rest.rsplit('/').next().unwrap_or(&rest)) {
                    it.files.insert(fold(&rest).into_owned());
                }
            }
        }
        from_args[from] = it;
        let it = &from_args[from];
        if let Some((root, under)) = home {
            if !read.contains_key(&root) {
                let list = tracked(&root).unwrap_or_else(|e| {
                    notes.say(format!("{e}: its folders are walked"));
                    Vec::new()
                });
                read.insert(root.clone(), list);
            }
            let mut any = false;
            for rel in read[&root].iter().filter_map(|t| t.under(&under)) {
                any = true;
                let path = format!("{}{rel}", it.prefix);
                if it.takes(&path, globs) {
                    listed.push((path, from));
                }
            }
            if any {
                notes.tracked.store(true, Ordering::Relaxed);
                continue;
            }
        }
        walks.push(Job::Dir(path.to_path_buf(), it.prefix.clone(), from));
    }
    let threads = std::thread::available_parallelism().map_or(4, |t| t.get());
    named.extend(on_disk(listed, &from_args, threads, notes));
    // Path order: the first matches of each thread's share are the ones worth keeping text for.
    named.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    let mut got = spread(named.len(), threads, make, &|i, a| visit(&named[i], a));
    if !walks.is_empty() {
        got.extend(walk(walks, &from_args, globs, notes, threads, make, visit));
    }
    Ok(got)
}

/// Where each argument really is. A file keeps its own name, and the folder it is in is looked up once:
/// a shell's `src/*.rs` names hundreds in one.
fn places(args: &[String], metas: &[fs::Metadata]) -> Vec<PathBuf> {
    let mut known: HashMap<PathBuf, PathBuf> = HashMap::new();
    let place = |(arg, meta): (&String, &fs::Metadata)| {
        let path = Path::new(arg);
        match (path.parent(), path.file_name()) {
            (Some(dir), Some(name)) if !meta.is_dir() => {
                let dir = if dir.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    dir
                };
                known
                    .entry(dir.to_path_buf())
                    .or_insert_with(|| config::canonical(dir))
                    .join(name)
            }
            _ => config::canonical(path),
        }
    };
    args.iter().zip(metas).map(place).collect()
}

impl Tracked {
    /// The path under a folder of the checkout, for a regular file there. A crafted index may name
    /// a file outside (`../x`): git refuses to add one, so it is no file of this checkout.
    fn under(&self, folder: &str) -> Option<&str> {
        let rest = inside(&self.path, folder)?;
        let sound = !self.path.split('/').any(|c| matches!(c, "" | "." | ".."))
            && !(cfg!(windows) && self.path.contains(['\\', ':']));
        (self.regular && sound).then_some(rest)
    }
}

/// The checkout a folder is in, and the folder's path in it, `/` at the end.
fn checkout(dir: &Path) -> Option<(PathBuf, String)> {
    let root = dir.ancestors().find(|a| a.join(".git").exists())?;
    let mut under = String::new();
    for c in dir.strip_prefix(root).ok()?.components() {
        under.push_str(&c.as_os_str().to_string_lossy());
        under.push('/');
    }
    Some((root.to_path_buf(), under))
}

/// `n` jobs over every core, taken in order.
fn spread<A: Send>(
    n: usize,
    threads: usize,
    make: &(impl Fn() -> A + Sync),
    job: &(impl Fn(usize, &mut A) + Sync),
) -> Vec<A> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut a = make();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                break a;
            }
            job(i, &mut a);
        }
    };
    std::thread::scope(|s| {
        let others: Vec<_> = (1..threads.min(n)).map(|_| s.spawn(work)).collect();
        let mut got = vec![work()];
        got.extend(others.into_iter().filter_map(|h| h.join().ok()));
        got
    })
}

/// Files found, by their place in the list, and folder links met, by their argument.
type Seen = (Vec<(usize, Item)>, Vec<(usize, String)>);

/// The listed files that are on disk as regular files, with no symlink on the way from the named
/// folder (`(path, its argument)`): the index says what was added, not what is there now. One read per
/// folder, not one stat per file, for the reason `code::tracked` gives.
fn on_disk(
    list: Vec<(String, usize)>,
    from_args: &[Named],
    threads: usize,
    notes: &Notes,
) -> Vec<Item> {
    let folder = |p: &str| p.trim_end_matches('/').rfind('/').map_or(0, |i| i + 1);
    let base = |from: usize| from_args[from].prefix.len();
    // By argument too: with `apart` two of them can list one file.
    let mut folders: HashMap<(usize, &str), HashMap<&str, usize>> = HashMap::new();
    for (i, (path, from)) in list.iter().enumerate() {
        let (mut dir, name) = path.split_at(folder(path));
        let new = !folders.contains_key(&(*from, dir));
        folders.entry((*from, dir)).or_default().insert(name, i);
        // The folders between, so that a symlink among them is seen.
        while new && dir.len() > base(*from) {
            dir = &dir[..folder(dir)];
            if folders.contains_key(&(*from, dir)) {
                break;
            }
            folders.insert((*from, dir), HashMap::new());
        }
    }
    let order: Vec<(usize, &str)> = folders.keys().copied().collect();
    let item = |i: usize, m: &fs::Metadata| Item {
        path: list[i].0.clone(),
        size: m.len(),
        mtime: vault::mtime(m),
        named: false,
        from: list[i].1,
    };
    let got = spread(
        order.len(),
        threads,
        &|| (Vec::new(), Vec::new()),
        &|k, (items, links): &mut Seen| {
            let (from, dir) = order[k];
            let mut want = folders[&order[k]].clone();
            let at = if dir.is_empty() { "." } else { dir };
            for e in fs::read_dir(at).into_iter().flatten().flatten() {
                let name = e.file_name();
                let name = name.to_string_lossy();
                let Ok(kind) = e.file_type() else { continue };
                if kind.is_symlink() {
                    links.push((from, format!("{dir}{name}/")));
                    want.remove(&*name);
                } else if kind.is_file()
                    && want.contains_key(&*name)
                    && let Ok(m) = e.metadata()
                    && let Some(i) = want.remove(&*name)
                {
                    items.push((i, item(i, &m)));
                }
            }
            // Not under that name: deleted, or named in another case or Unicode form.
            for i in want.into_values() {
                match fs::symlink_metadata(&list[i].0) {
                    Ok(m) if m.is_file() => items.push((i, item(i, &m))),
                    Ok(_) => {}
                    Err(e) => notes.closed(&list[i].0, &e),
                }
            }
        },
    );
    let links: HashSet<(usize, &str)> = got
        .iter()
        .flat_map(|(_, l)| l.iter().map(|(from, l)| (*from, l.as_str())))
        .filter(|l| folders.contains_key(l))
        .collect();
    let through_link = |i: usize| {
        let (path, from) = &list[i];
        links
            .iter()
            .any(|(f, l)| f == from && l.len() > base(*from) && path.starts_with(l))
    };
    let dropped: HashSet<usize> = if links.is_empty() {
        HashSet::new()
    } else {
        (0..list.len()).filter(|&i| through_link(i)).collect()
    };
    got.into_iter()
        .flat_map(|(items, _)| items)
        .filter(|(i, _)| !dropped.contains(i))
        .map(|(_, item)| item)
        .collect()
}

enum Job {
    /// The folder, its shown path with `/` at the end, and the argument it was found through.
    Dir(PathBuf, String, usize),
    Files(Vec<Item>),
}

/// A walk across every core that visits each file on the thread that listed its folder: opening
/// files is nearly all the cost of a big tree, and threads opening neighbours in one folder slow
/// each other down (measured: 8.5 s against 5.8 s for 170k opens).
fn walk<A: Send>(
    start: Vec<Job>,
    from_args: &[Named],
    globs: &Globs,
    notes: &Notes,
    threads: usize,
    make: &(impl Fn() -> A + Sync),
    visit: &(impl Fn(&Item, &mut A) + Sync),
) -> Vec<A> {
    // Jobs queued or running, and a count of pushes: a thread that found every queue empty sleeps
    // only if nothing was pushed since it started looking.
    let state = Mutex::new((start.len(), 0u64));
    let ready = Condvar::new();
    // A queue per thread. Its owner takes the newest job and stays in its own corner of the tree;
    // an idle thread steals the oldest, the one furthest from where the owner is working.
    let queues: Vec<Mutex<VecDeque<Job>>> = (0..threads).map(|_| Mutex::default()).collect();
    queues[0].lock().unwrap().extend(start);
    let take = |me: usize| loop {
        let seen = state.lock().unwrap().1;
        if let Some(j) = queues[me].lock().unwrap().pop_back() {
            return Some(j);
        }
        for k in 1..threads {
            if let Some(j) = queues[(me + k) % threads].lock().unwrap().pop_front() {
                return Some(j);
            }
        }
        let st = ready
            .wait_while(state.lock().unwrap(), |st| st.0 > 0 && st.1 == seen)
            .unwrap();
        if st.0 == 0 {
            return None;
        }
    };
    let work = |me: usize| {
        let mut a = make();
        while let Some(job) = take(me) {
            let files = match job {
                Job::Files(files) => files,
                Job::Dir(dir, shown, from) => {
                    let (mut files, mut more) =
                        list_dir(&dir, &shown, from, from_args, globs, notes);
                    while files.len() > BATCH {
                        more.push(Job::Files(files.split_off(files.len() - BATCH)));
                    }
                    if !more.is_empty() {
                        state.lock().unwrap().0 += more.len();
                        queues[me].lock().unwrap().extend(more);
                        state.lock().unwrap().1 += 1;
                        ready.notify_all();
                    }
                    files
                }
            };
            for f in &files {
                visit(f, &mut a);
            }
            let mut st = state.lock().unwrap();
            st.0 -= 1;
            if st.0 == 0 {
                ready.notify_all();
            }
        }
        a
    };
    std::thread::scope(|s| {
        let work = &work;
        let all: Vec<_> = (0..threads).map(|me| s.spawn(move || work(me))).collect();
        all.into_iter().filter_map(|h| h.join().ok()).collect()
    })
}

/// One walked folder: its files, and its folders as jobs. A checkout met on the way gives its
/// tracked files instead, so what it ignores is not searched.
fn list_dir(
    dir: &Path,
    shown: &str,
    from: usize,
    from_args: &[Named],
    globs: &Globs,
    notes: &Notes,
) -> (Vec<Item>, Vec<Job>) {
    let it = &from_args[from];
    let (mut files, mut more) = (Vec::new(), Vec::new());
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            notes.closed(shown, &e);
            return (files, more);
        }
    };
    let (mut git, mut skipped) = (false, Vec::new());
    for e in entries.flatten() {
        let Ok(kind) = e.file_type() else { continue };
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name == ".git" {
            git = true;
        } else if kind.is_dir() {
            let path = format!("{shown}{name}/");
            if globs.drops(&path[it.prefix.len()..path.len() - 1]) {
                continue;
            }
            if it.whole || !SKIP.contains(&&*name) {
                more.push(Job::Dir(e.path(), path, from));
            } else if !it.folders.iter().any(|f| fold(f) == fold(&path)) {
                skipped.push(path);
            }
        } else if kind.is_file() {
            let path = format!("{shown}{name}");
            if it.takes(&path, globs)
                && let Ok(m) = e.metadata()
            {
                files.push(Item {
                    path,
                    size: m.len(),
                    mtime: vault::mtime(&m),
                    named: false,
                    from,
                });
            }
        }
    }
    if git && !it.whole {
        match tracked(&config::canonical(dir)) {
            Ok(list) if !list.is_empty() => {
                notes.tracked.store(true, Ordering::Relaxed);
                let list = list
                    .iter()
                    .filter_map(|t| t.under(""))
                    .map(|rel| (format!("{shown}{rel}"), from))
                    .filter(|(path, _)| it.takes(path, globs))
                    .collect();
                return (on_disk(list, from_args, 1, notes), Vec::new());
            }
            // Nothing added yet: every file is new.
            Ok(_) => {}
            Err(e) => notes.say(format!("{e}: its folders are walked")),
        }
    }
    if !skipped.is_empty() {
        notes.skipped.lock().unwrap().append(&mut skipped);
    }
    (files, more)
}
