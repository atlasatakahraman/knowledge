//! `knowledge size [path...]`: bytes, files and lines, by file type or by named path, from the set
//! `grep` searches.
use crate::glob::Globs;
use crate::state::{J, obj};
use crate::tree::{self, Item, Notes};
use crate::{Args, Fault, PATTERN, emit};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const USAGE: &str = "knowledge size [path...] [--each] [--bytes] [--glob <glob>]... \
[--limit N] [--all] [--json]";

/// A file is read in pieces of this size, so a large one takes no more memory than a small one.
const PIECE: usize = 64 << 10;

#[derive(Clone, Copy, Default)]
struct Sum {
    bytes: u64,
    files: u64,
    lines: u64,
}

impl Sum {
    fn add(&mut self, o: Sum) {
        self.bytes += o.bytes;
        self.files += o.files;
        self.lines += o.lines;
    }
}

/// What each thread gathers: a sum per argument, or per file type.
struct Share {
    buf: Vec<u8>,
    sums: HashMap<(usize, String), Sum>,
}

pub fn run(raw: &[String]) -> Result<u8, Fault> {
    let args = Args::strict(
        raw,
        &["glob", "limit"],
        &["each", "bytes", "all", "json"],
        PATTERN,
    )?;
    let (each, lines, json) = (args.has("each"), !args.has("bytes"), args.has("json"));
    let limit = tree::limit(&args)?;
    let globs = Globs::new(args.all("glob"))?;
    let notes = Notes::default();
    let here = [".".to_string()];
    let paths = if args.words.is_empty() {
        &here[..]
    } else {
        &args.words
    };
    let shares = tree::each(
        paths,
        args.has("all"),
        each,
        &globs,
        &notes,
        &|| Share {
            buf: if lines { vec![0; PIECE] } else { Vec::new() },
            sums: HashMap::new(),
        },
        &|f: &Item, share: &mut Share| {
            let n = if lines {
                lines_of(&f.path, &mut share.buf).unwrap_or_else(|e| {
                    notes.closed(&f.path, &e);
                    0
                })
            } else {
                0
            };
            let key = if each {
                (f.from, String::new())
            } else {
                (0, kind(&f.path))
            };
            share.sums.entry(key).or_default().add(Sum {
                bytes: f.size,
                files: 1,
                lines: n,
            });
        },
    )?;
    let mut sums: HashMap<(usize, String), Sum> = HashMap::new();
    for (key, sum) in shares.into_iter().flat_map(|s| s.sums) {
        sums.entry(key).or_default().add(sum);
    }
    let mut total = Sum::default();
    sums.values().for_each(|s| total.add(*s));
    let mut rows: Vec<(String, Sum)> = if each {
        // A path that holds no file has its row too, or it would look forgotten.
        let named = paths.iter().enumerate();
        named
            .map(|(i, arg)| {
                let sum = sums.get(&(i, String::new())).copied();
                (arg.clone(), sum.unwrap_or_default())
            })
            .collect()
    } else {
        sums.into_iter().map(|((_, k), s)| (k, s)).collect()
    };
    rows.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes).then_with(|| a.0.cmp(&b.0)));
    let more = rows.len().saturating_sub(limit);
    rows.truncate(limit);

    if json {
        emit(&tree::json(as_json(&rows, total, each, lines)));
    } else if total.files > 0 {
        // Paths inside one another would count twice, so there is no total with `--each`.
        if !each {
            rows.push(("total".into(), total));
        }
        emit(&table(&rows, lines));
    }
    if more > 0 {
        eprintln!("+{more} more rows (--limit 0 for all)");
    }
    notes.print(total.files > 0);
    Ok(u8::from(total.files == 0))
}

/// `.rs`, in lower case, or `(none)`.
fn kind(path: &str) -> String {
    Path::new(path).extension().map_or_else(
        || "(none)".into(),
        |e| format!(".{}", e.to_string_lossy().to_lowercase()),
    )
}

/// How many lines `grep` would number: a last line without a newline is one. A binary file has none.
fn lines_of(path: &str, buf: &mut [u8]) -> std::io::Result<u64> {
    let mut file = File::open(path)?;
    let (mut at, mut lines, mut last) = (0, 0, b'\n');
    loop {
        let n = match file.read(buf) {
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            n => n?,
        };
        let Some(&end) = buf[..n].last() else {
            return Ok(lines + u64::from(last != b'\n'));
        };
        if tree::binary(at, &buf[..n]) {
            return Ok(0);
        }
        lines += memchr::memchr_iter(b'\n', &buf[..n]).count() as u64;
        (at, last) = (at + n, end);
    }
}

fn as_json(rows: &[(String, Sum)], total: Sum, each: bool, lines: bool) -> J {
    let put = |mut o: J, s: &Sum| {
        o.set("bytes", J::n(s.bytes as i64));
        o.set("files", J::n(s.files as i64));
        if lines {
            o.set("lines", J::n(s.lines as i64));
        }
        o
    };
    let name = if each { "path" } else { "type" };
    let items = rows.iter().map(|(k, s)| put(obj([(name, J::s(k))]), s));
    let mut out = obj([("rows", J::Arr(items.collect()))]);
    if !each {
        out.set("total", put(J::Obj(Vec::new()), &total));
    }
    out
}

/// The columns, numbers to the right, the name last.
fn table(rows: &[(String, Sum)], lines: bool) -> String {
    let mut cells = vec![["bytes", "size", "files", "lines"].map(String::from)];
    cells.extend(rows.iter().map(|(_, s)| {
        [
            s.bytes.to_string(),
            readable(s.bytes),
            s.files.to_string(),
            s.lines.to_string(),
        ]
    }));
    let shown = if lines { 4 } else { 3 };
    let width: Vec<usize> = (0..shown)
        .map(|c| cells.iter().map(|r| r[c].len()).max().unwrap_or(0))
        .collect();
    let names = std::iter::once("").chain(rows.iter().map(|(k, _)| k.as_str()));
    let mut out = String::new();
    for (row, name) in cells.iter().zip(names) {
        let line: Vec<String> = (0..shown)
            .map(|c| format!("{:>1$}", row[c], width[c]))
            .collect();
        let line = format!("{}  {}", line.join("  "), tree::safe(name));
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

/// `1.4 MB`, of 1,024 each.
fn readable(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let (mut n, mut unit) = (bytes as f64 / 1024.0, "KB");
    for next in ["MB", "GB"] {
        // 1023.96 KB would print as 1024.0.
        if n < 1023.95 {
            break;
        }
        (n, unit) = (n / 1024.0, next);
    }
    format!("{n:.1} {unit}")
}
