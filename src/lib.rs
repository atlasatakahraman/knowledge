//! knowledge: the engine, as a library its two binaries share (spec D9, K30, item 44). `knowledge`
//! runs every hook, the doctor and `setup`; `knowledge-code` holds the code map, whose grammars
//! double the exe and would slow every hook spawn. Stable Rust, no async runtime, arguments parsed
//! by hand. `unsafe` is denied everywhere except the one Windows call in `win.rs` (owner,
//! 2026-11-22: a detached child must not hold the hook's pipe).
#![deny(unsafe_code)]

pub mod budget;
pub mod capture;
pub mod code;
pub mod compile;
pub mod config;
pub mod doctor;
pub mod events;
pub mod fetch;
pub mod files;
pub mod glob;
pub mod graph;
pub mod grep;
pub mod guard;
pub mod harness;
pub mod health;
pub mod help;
pub mod hook;
pub mod hubs;
pub mod index;
pub mod instructions;
pub mod ledger;
pub mod linkcheck;
pub mod mcp;
pub mod memory;
pub mod note;
pub mod packs;
pub mod recorder;
pub mod records;
pub mod rules;
pub mod search;
pub mod session;
pub mod setup;
pub mod size;
pub mod state;
pub mod time;
pub mod tree;
pub mod update;
pub mod usage;
pub mod vault;
#[cfg(windows)]
mod win;

use std::fmt;
use std::io::Write;
use std::path::Path;

/// Every fallible function returns this ([[Hard-Rules]] § Working preferences: `Fault`, never
/// `Result<_, String>`). Named `Fault` so it never collides with an `Error` already in scope.
#[derive(Debug)]
pub enum Fault {
    Io(String, std::io::Error),
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    Config(String),
    Usage(String),
    Net(String),
}

impl Fault {
    pub fn io(path: &Path, e: std::io::Error) -> Fault {
        Fault::Io(path.display().to_string(), e)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Io(path, e) => write!(f, "{path}: {e}"),
            Fault::Sql(e) => write!(f, "index: {e}"),
            Fault::Json(e) => write!(f, "json: {e}"),
            Fault::Config(m) | Fault::Usage(m) | Fault::Net(m) => f.write_str(m),
        }
    }
}

impl From<rusqlite::Error> for Fault {
    fn from(e: rusqlite::Error) -> Self {
        Fault::Sql(e)
    }
}

impl From<serde_json::Error> for Fault {
    fn from(e: serde_json::Error) -> Self {
        Fault::Json(e)
    }
}

/// Positional words, `--flag` switches and `--flag value` options. `valued` names the options
/// that take a value; any other `--x` is a switch.
pub struct Args {
    pub words: Vec<String>,
    flags: Vec<(String, String)>,
}

/// [`Args::strict`]'s hint for a verb that takes a pattern.
pub const PATTERN: &str = " (a pattern that starts with - goes after --)";

impl Args {
    pub fn parse(raw: &[String], valued: &[&str]) -> Result<Args, Fault> {
        let mut words = Vec::new();
        let mut flags = Vec::new();
        let mut it = raw.iter();
        while let Some(a) = it.next() {
            match a.strip_prefix("--") {
                Some(name) if valued.contains(&name) => {
                    let v = it
                        .next()
                        .ok_or_else(|| Fault::Usage(format!("--{name} needs a value")))?;
                    flags.push((name.to_string(), v.clone()));
                }
                Some(name) => flags.push((name.to_string(), String::new())),
                None => words.push(a.clone()),
            }
        }
        Ok(Args { words, flags })
    }

    /// `parse` for a verb where a switch it does not know is a fault, one dash included: `-n` is
    /// never searched for, and a misspelt `--pack` never sets up something else. `--name=value`
    /// works; `--` ends the switches. A switch of one letter has one dash. `hint` ends the fault.
    pub fn strict(
        raw: &[String],
        valued: &[&str],
        switches: &[&str],
        hint: &str,
    ) -> Result<Args, Fault> {
        let (mut words, mut flags) = (Vec::new(), Vec::new());
        let mut it = raw.iter();
        while let Some(a) = it.next() {
            if a == "--" {
                words.extend(it.by_ref().cloned());
                break;
            }
            if !a.starts_with('-') {
                words.push(a.clone());
                continue;
            }
            let (name, value) = a
                .split_once('=')
                .map_or((a.as_str(), None), |(n, v)| (n, Some(v.to_string())));
            let name = match name.strip_prefix("--") {
                Some(n) if n.len() > 1 => n,
                None if name.len() == 2 => &name[1..],
                _ => "",
            };
            let value = if valued.contains(&name) {
                value
                    .or_else(|| it.next().cloned())
                    .ok_or_else(|| Fault::Usage(format!("{a} needs a value")))?
            } else if switches.contains(&name) && value.is_none() {
                String::new()
            } else {
                return Err(Fault::Usage(format!("unknown switch {a}{hint}")));
            };
            flags.push((name.to_string(), value));
        }
        Ok(Args { words, flags })
    }

    /// More than `most` plain words is a fault that names the first one too many: `--packs code git`
    /// would otherwise lose `git` without a word.
    pub fn at_most(&self, most: usize, hint: &str) -> Result<(), Fault> {
        match self.words.get(most) {
            Some(w) => Err(Fault::Usage(format!("{w}: one word too many{hint}"))),
            None => Ok(()),
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.flags.iter().any(|(n, _)| n == name)
    }

    /// An option's value: the last one given.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.all(name).last()
    }

    /// Every value of a repeated option, in order.
    pub fn all(&self, name: &str) -> impl Iterator<Item = &str> {
        self.flags
            .iter()
            .filter(move |(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// A numeric option, or `default` when absent.
    pub fn num<T: std::str::FromStr>(&self, name: &str, default: T) -> Result<T, Fault> {
        match self.get(name) {
            None => Ok(default),
            Some(v) => v.parse().map_err(|_| {
                let dash = if name.len() == 1 { "-" } else { "--" };
                Fault::Usage(format!("{dash}{name}: not a number: {v}"))
            }),
        }
    }
}

/// Write to stdout, ignoring a closed pipe: `knowledge find x | head` must not abort.
pub fn emit(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

/// `knowledge-code` beside this binary: where the code verbs live (spec item 44).
pub fn code_exe() -> Result<std::path::PathBuf, Fault> {
    let exe = std::env::current_exe().map_err(|e| Fault::Config(format!("current_exe: {e}")))?;
    Ok(exe.with_file_name(format!("knowledge-code{}", std::env::consts::EXE_SUFFIX)))
}

/// The process's exit code for a fault: a usage or setup fault is 2, as `main` returns it.
pub fn report(result: Result<u8, Fault>) -> std::process::ExitCode {
    match result {
        Ok(code) => std::process::ExitCode::from(code),
        Err(f) => {
            eprintln!("knowledge: {f}");
            std::process::ExitCode::from(2)
        }
    }
}
