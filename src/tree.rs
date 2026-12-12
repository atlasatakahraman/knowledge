//! Which files a checkout holds, read from git's index without starting git: the code map's file
//! set.
use crate::{Fault, state};
use std::fs;
use std::path::Path;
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
