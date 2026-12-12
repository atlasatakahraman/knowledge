//! Globs as one regex, and the two rules `grep`'s pattern shares with them: smart case, and
//! Git Bash's rewrite of a leading `/` undone.
use crate::Fault;
use regex::{Regex, RegexBuilder};

/// Which files a search keeps, tested on the path under the folder the user named.
#[derive(Default)]
pub struct Globs {
    take: Option<Regex>,
    leave: Option<Regex>,
}

impl Globs {
    /// `!` in front excludes; with no plain glob, everything not excluded is kept.
    pub fn new<'a>(globs: impl Iterator<Item = &'a str>) -> Result<Globs, Fault> {
        let (mut take, mut leave) = (Vec::new(), Vec::new());
        for g in globs {
            let g = unbash(g);
            match g.strip_prefix('!') {
                // As .gitignore does, an excluded folder takes everything in it along.
                Some(x) => leave.push(format!("{}(?:/.*)?", translate(x)?)),
                None => take.push(translate(&g)?),
            }
        }
        Ok(Globs {
            take: union(&take)?,
            leave: union(&leave)?,
        })
    }

    pub fn keeps(&self, rel: &str) -> bool {
        self.take.as_ref().is_none_or(|r| r.is_match(rel)) && !self.drops(rel)
    }

    /// Excluded by a `!` glob: for a folder, with everything in it.
    pub fn drops(&self, rel: &str) -> bool {
        self.leave.as_ref().is_some_and(|r| r.is_match(rel))
    }
}

fn union(parts: &[String]) -> Result<Option<Regex>, Fault> {
    if parts.is_empty() {
        return Ok(None);
    }
    RegexBuilder::new(&format!(r"\A(?:{})\z", parts.join("|")))
        .dot_matches_new_line(true)
        .build()
        .map(Some)
        .map_err(|e| Fault::Usage(format!("glob: {e}")))
}

/// One glob as a regex over the whole relative path. `*` and `?` stay inside one folder, `**`
/// crosses. Without a `/` it names a file wherever it is, with one the path from the named folder.
fn translate(glob: &str) -> Result<String, Fault> {
    let bad = |why: &str| Fault::Usage(format!("glob {glob}: {why}"));
    // A `\` separates folders on Windows, as in every path there; elsewhere it escapes.
    let g = if cfg!(windows) {
        glob.replace('\\', "/")
    } else {
        glob.to_string()
    };
    let g = g.strip_prefix("./").unwrap_or(&g);
    let anchored = g.contains('/');
    let g = g.trim_start_matches('/');
    if g.is_empty() {
        return Err(bad("empty"));
    }
    let mut out = String::from(match (anchored, g.contains(char::is_uppercase)) {
        (true, true) => "(?:",
        (true, false) => "(?i:",
        (false, true) => "(?:(?:.*/)?",
        (false, false) => "(?i:(?:.*/)?",
    });
    let mut open = Vec::new(); // what `start` was at each `{`: every branch begins there
    let mut it = g.chars().peekable();
    let mut start = true; // at the start of a folder or file name, where `**/` may stand for none
    while let Some(c) = it.next() {
        let first = std::mem::replace(&mut start, c == '/');
        match c {
            '*' if it.peek() == Some(&'*') => {
                while it.next_if_eq(&'*').is_some() {}
                if first && it.next_if_eq(&'/').is_some() {
                    out.push_str("(?:.*/)?");
                    start = true;
                } else {
                    out.push_str(".*");
                }
            }
            '*' => out.push_str("[^/]*"),
            '?' => out.push_str("[^/]"),
            '[' => {
                let not = it.next_if(|c| matches!(c, '!' | '^')).is_some();
                out.push_str(if not { "[^/" } else { "[" });
                let mut any = false;
                loop {
                    match it.next() {
                        None => return Err(bad("[ without ]")),
                        // `[]a]` holds a `]`.
                        Some(']') if any => break,
                        // A range; first, last or doubled it is a plain `-`.
                        Some('-') if any && !matches!(it.peek(), Some('-' | ']')) => out.push('-'),
                        Some(c) => out.push_str(&regex::escape(c.encode_utf8(&mut [0; 4]))),
                    }
                    any = true;
                }
                out.push(']');
            }
            '{' => {
                open.push(first);
                out.push_str("(?:");
                start = first;
            }
            '}' if !open.is_empty() => {
                open.pop();
                out.push(')');
            }
            ',' if !open.is_empty() => {
                out.push('|');
                start = open.last() == Some(&true);
            }
            '\\' => match it.next() {
                Some(c) => out.push_str(&regex::escape(c.encode_utf8(&mut [0; 4]))),
                None => return Err(bad("ends in \\")),
            },
            c => out.push_str(&regex::escape(c.encode_utf8(&mut [0; 4]))),
        }
    }
    if !open.is_empty() {
        return Err(bad("{ without }"));
    }
    out.push(')');
    Ok(out)
}

/// Whether a regex asks for upper case: a letter that stands for itself. The letter of an escape
/// (`\S`, `\p{Lu}`, `\x4F`) or of a group's head (`(?P<Name>`) does not.
pub fn has_upper(pattern: &str) -> bool {
    let mut it = pattern.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\\' => {
                if matches!(it.next(), Some('p' | 'P' | 'x' | 'u' | 'U')) {
                    if it.next_if_eq(&'{').is_some() {
                        it.by_ref().find(|c| *c == '}');
                    } else {
                        // `\pL`, `\x4F`, `\u004F`
                        while it.next_if(char::is_ascii_hexdigit).is_some() {}
                        it.next_if(|c| c.is_ascii_uppercase());
                    }
                }
            }
            '(' if it.next_if_eq(&'?').is_some() => {
                it.by_ref().find(|c| matches!(c, ':' | ')' | '>'));
            }
            c if c.is_uppercase() => return true,
            _ => {}
        }
    }
    false
}

/// Git Bash hands a Windows program `/repos/` as `C:/Program Files/Git/repos/`: a pattern or a glob
/// gets its `/` back. Only where bash started this process, and only its own folder.
pub fn unbash(s: &str) -> String {
    if !cfg!(windows) || std::env::var_os("MSYSTEM").is_none() {
        return s.to_string();
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut s = s.to_string();
    for dir in std::env::split_paths(&path) {
        let dir = dir.to_string_lossy().replace('\\', "/");
        if let Some(root) = dir.strip_suffix("/usr/bin").filter(|r| !r.is_empty()) {
            s = s.replace(&format!("{root}/"), "/");
        }
    }
    s
}
