//! `knowledge grep <regex> [path...]`: the lines that match, over every core, in one process. It
//! never reads stdin, so it cannot wait on a pipe nobody writes to (as `rg` does without a path).
use crate::glob::{self, Globs};
use crate::state::{J, obj};
use crate::tree::{self, Item, Notes};
use crate::{Args, Fault, PATTERN, emit};
use regex::bytes::{Regex, RegexBuilder};
use std::fs::File;
use std::io::Read;

pub const USAGE: &str = "knowledge grep <regex> [path...] [--glob <glob>]... [--context N] \
[--count | --files] [--limit N] [--all] [--json]";

/// A printed line's length, in characters.
const CUT: usize = 200;
/// How much of a long line is kept before its match.
const LEAD: usize = 60;
/// A text file over this is left out unless it is named: every thread holds one file whole.
const LARGE: u64 = 64 << 20;
/// A read buffer that grew past this is let go after its file.
const SPARE: usize = 4 << 20;

struct Line {
    no: usize,
    text: String,
    /// False for a `--context` line.
    hit: bool,
}

/// One file's answer: how many lines it has to print, and the text of the first ones.
struct Found {
    path: String,
    lines: usize,
    text: Vec<Line>,
}

/// What each thread gathers.
struct Share {
    re: Regex,
    buf: Vec<u8>,
    /// Files whose lines are kept, and how many lines that is.
    kept: Vec<Found>,
    held: usize,
    /// Past this path no text is worth keeping: `limit` lines come before it.
    past: Option<String>,
    /// The other files that matched.
    rest: Vec<Found>,
    binary: Vec<String>,
    large: Vec<String>,
}

pub fn run(raw: &[String]) -> Result<u8, Fault> {
    let args = Args::strict(
        raw,
        &["glob", "context", "limit"],
        &["count", "files", "all", "json"],
        PATTERN,
    )
    .map_err(|fault| name_own(fault, raw))?;
    let Some((pattern, paths)) = args.words.split_first() else {
        return Err(Fault::Usage(USAGE.into()));
    };
    let (count, files, context) = (
        args.has("count"),
        args.has("files"),
        args.num("context", 0usize)?,
    );
    if usize::from(count) + usize::from(files) + usize::from(context > 0) > 1 {
        return Err(Fault::Usage(
            "--count, --files and --context: one of them".into(),
        ));
    }
    let limit = tree::limit(&args)?;
    let pattern = glob::unbash(pattern);
    let re = RegexBuilder::new(&pattern)
        .case_insensitive(!glob::has_upper(&pattern))
        .multi_line(true)
        .crlf(true)
        .build()
        .map_err(|e| Fault::Usage(e.to_string()))?;
    let globs = Globs::new(args.all("glob"))?;
    let notes = Notes::default();
    let want = Want {
        context,
        first: files,
        limit: if count || files { 0 } else { limit },
    };
    let shares = tree::each(
        paths,
        args.has("all"),
        false,
        &globs,
        &notes,
        // A clone has its own scratch space, so the threads never wait for one another's.
        &|| Share {
            re: re.clone(),
            buf: Vec::new(),
            kept: Vec::new(),
            held: 0,
            past: None,
            rest: Vec::new(),
            binary: Vec::new(),
            large: Vec::new(),
        },
        &|f, share| share.visit(f, &want, &notes),
    )?;
    let (mut found, mut binary, mut large) = (Vec::new(), Vec::new(), Vec::new());
    for s in shares {
        found.extend(s.kept);
        found.extend(s.rest);
        binary.extend(s.binary);
        large.extend(s.large);
    }
    found.sort_unstable_by(|a, b| a.path.cmp(&b.path));

    let json = args.has("json");
    if count || files {
        print_files(&found[..found.len().min(limit)], count, json);
        if found.len() > limit {
            eprintln!("+{} more files (--limit 0 for all)", found.len() - limit);
        }
    } else {
        print_lines(&found, limit, context > 0, json);
    }
    tree::some("binary, not searched", &mut binary);
    tree::some("over 64 MB, searched only when named", &mut large);
    notes.print(!found.is_empty());
    if found.is_empty() && pattern.contains(r"\n") {
        eprintln!(r"a match is inside one line: \n matches nothing");
    }
    if found.is_empty() && escaped_bar(&pattern) {
        eprintln!(r#""or" is a bare | here: \| is the character itself"#);
    }
    Ok(u8::from(found.is_empty()))
}

/// Whether a pattern holds `\|` outside a `[...]`: how `grep` writes "or". Read as a literal bar it
/// finds nothing, and that looks like a true answer.
fn escaped_bar(pattern: &str) -> bool {
    let mut class = 0;
    let mut it = pattern.chars();
    while let Some(c) = it.next() {
        match c {
            '\\' => {
                if it.next() == Some('|') && class == 0 {
                    return true;
                }
            }
            '[' => class += 1,
            ']' if class > 0 => class -= 1,
            _ => {}
        }
    }
    false
}

/// A refused switch that is `grep`'s, with what does its work here. All of them at once: `-rn`,
/// `--include` and `-l` come together, and each fault on its own would cost another try.
fn name_own(fault: Fault, raw: &[String]) -> Fault {
    let own: Vec<String> = raw
        .iter()
        .take_while(|a| *a != "--")
        .filter(|a| a.starts_with('-'))
        .filter_map(|a| own(a))
        .flatten()
        .collect();
    if own.is_empty() {
        return fault;
    }
    Fault::Usage(format!("{fault}\nhere {}", own.join(", ")))
}

/// `None` for a switch, or a group like `-rn`, that is not all `grep`'s.
fn own(switch: &str) -> Option<Vec<String>> {
    let (dash, names) = match switch.strip_prefix("--") {
        Some(long) => ("--", vec![long.split('=').next()?.to_string()]),
        // `-A3`: the number is no switch.
        None => (
            "-",
            switch[1..]
                .chars()
                .filter(|c| !c.is_ascii_digit())
                .map(String::from)
                .collect(),
        ),
    };
    let name = |n: String| {
        let does = match n.as_str() {
            "r" | "R" | "recursive" | "n" | "line-number" | "E" | "extended-regexp" => "always on",
            "i" | "ignore-case" => "(?i) in front of the pattern",
            "l" | "files-with-matches" => "--files",
            "c" => "--count",
            "A" | "B" | "C" | "after-context" | "before-context" => "--context N",
            "include" => "--glob <glob>",
            "exclude" | "exclude-dir" => "--glob '!<glob>'",
            "o" | "only-matching" | "v" | "invert-match" | "P" | "perl-regexp" => {
                "only in rg (rg <pattern> .)"
            }
            _ => return None,
        };
        Some(format!("{dash}{n} is {does}"))
    };
    names.into_iter().map(name).collect()
}

fn print_files(found: &[Found], count: bool, json: bool) {
    if json {
        let items = found.iter().map(|f| {
            let mut o = obj([("path", J::s(&f.path))]);
            if count {
                o.set("count", J::n(f.lines as i64));
            }
            o
        });
        return emit(&tree::json(J::Arr(items.collect())));
    }
    let mut out = String::new();
    for f in found {
        out.push_str(&tree::safe(&f.path));
        if count {
            out.push_str(&format!(":{}", f.lines));
        }
        out.push('\n');
    }
    emit(&out);
}

fn print_lines(found: &[Found], limit: usize, context: bool, json: bool) {
    let (mut out, mut items) = (String::new(), Vec::new());
    let (mut room, mut more, mut files) = (limit, 0, 0);
    let mut last: Option<(&str, usize)> = None;
    for f in found {
        let path = tree::safe(&f.path);
        let n = f.lines.min(room);
        for l in f.text.iter().take(n) {
            if json {
                let mut o = obj([
                    ("path", J::s(&f.path)),
                    ("line", J::n(l.no as i64)),
                    ("text", J::s(&l.text)),
                ]);
                if context {
                    o.set("match", J::Bool(l.hit));
                }
                items.push(o);
                continue;
            }
            if context && last.is_some_and(|at| at != (f.path.as_str(), l.no - 1)) {
                out.push_str("--\n");
            }
            last = Some((&f.path, l.no));
            let sep = if l.hit { ':' } else { '-' };
            out.push_str(&format!(
                "{path}{sep}{}{sep} {}\n",
                l.no,
                tree::safe(&l.text)
            ));
        }
        room -= n;
        if f.lines > n {
            more += f.lines - n;
            files += 1;
        }
    }
    emit(&if json { tree::json(J::Arr(items)) } else { out });
    if more > 0 {
        let what = if context { " lines" } else { "" };
        eprintln!("+{more} more{what} in {files} files (--limit 0 for all)");
    }
}

/// What to take from each file.
struct Want {
    context: usize,
    /// Stop at a file's first match.
    first: bool,
    /// The most lines that will be printed: no thread needs the text of more.
    limit: usize,
}

impl Share {
    fn visit(&mut self, f: &Item, want: &Want, notes: &Notes) {
        let len = match self.read(f) {
            Ok(Some(len)) => len,
            Ok(None) => return,
            Err(e) => return notes.closed(&f.path, &e),
        };
        let data = &self.buf[..len];
        let data = data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(data);
        let late = self.past.as_ref().is_some_and(|p| f.path > *p);
        let room = if late { 0 } else { want.limit };
        let (lines, text) = search(&self.re, data, want, room);
        if self.buf.len() > SPARE {
            self.buf = Vec::new();
        }
        if lines == 0 {
            return;
        }
        let found = Found {
            path: f.path.clone(),
            lines,
            text,
        };
        if room == 0 {
            return self.rest.push(found);
        }
        self.held += found.text.len();
        self.kept.push(found);
        if self.held / 2 > want.limit {
            self.prune(want.limit);
        }
    }

    /// Keep the text of the first `limit` lines in path order, and only the count of the others. It
    /// bounds the memory of a broad pattern: a thread never holds much over two limits' worth.
    fn prune(&mut self, limit: usize) {
        self.kept.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        let (mut held, mut n) = (0, 0);
        while held < limit && n < self.kept.len() {
            held += self.kept[n].text.len();
            n += 1;
        }
        self.held = held;
        self.past = self.kept.get(n.saturating_sub(1)).map(|f| f.path.clone());
        self.rest.extend(self.kept.drain(n..).map(|f| Found {
            text: Vec::new(),
            ..f
        }));
    }

    /// The file into this thread's buffer, reused from file to file: a fresh allocation each time
    /// costs fresh pages from the system. `None` for a file that is not searched. The first bytes
    /// decide that before the rest is read: under `--all`, `target/` holds hundreds of MB of
    /// binaries. Plain reads, not `read_to_end`, which asks for the size, the position and the end:
    /// three more system calls a file.
    fn read(&mut self, f: &Item) -> std::io::Result<Option<usize>> {
        let mut file = File::open(&f.path)?;
        let buf = &mut self.buf;
        if buf.is_empty() {
            buf.resize(1 << 16, 0);
        }
        let mut len = 0;
        loop {
            if len == buf.len() {
                buf.resize(len * 2, 0);
            }
            let n = match file.read(&mut buf[len..]) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                n => n?,
            };
            if tree::binary(len, &buf[len..len + n]) {
                if f.named {
                    self.binary.push(f.path.clone());
                }
                return Ok(None);
            }
            len += n;
            if n == 0 {
                return Ok(Some(len));
            }
            if len >= tree::HEAD && f.size > LARGE && !f.named {
                self.large.push(f.path.clone());
                return Ok(None);
            }
        }
    }
}

/// Where the next matching line is: its start, its end without `\r\n`, and the match's offset.
struct Hits<'a> {
    re: &'a Regex,
    data: &'a [u8],
    at: usize,
    /// Set once a match crossed a line: from there each line is searched alone. Searching the rest
    /// again after every such match would cost the square of the file's length.
    alone: bool,
}

impl Iterator for Hits<'_> {
    type Item = (usize, usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let data = self.data;
        if !self.alone && self.at < data.len() {
            let m = self.re.find_at(data, self.at)?;
            let start = memchr::memrchr(b'\n', &data[..m.start()]).map_or(0, |i| i + 1);
            if start == data.len() {
                return None; // past the last newline there is no line
            }
            let (end, next) = line_end(data, start);
            if m.end() <= end {
                self.at = next;
                return Some((start, end, m.start() - start));
            }
            self.alone = true;
            self.at = start;
        }
        while self.at < data.len() {
            let start = self.at;
            let (end, next) = line_end(data, start);
            self.at = next;
            if let Some(m) = self.re.find(&data[start..end]) {
                return Some((start, end, m.start()));
            }
        }
        None
    }
}

/// A line's end without `\r\n`, and where the next one starts.
fn line_end(data: &[u8], start: usize) -> (usize, usize) {
    let end = memchr::memchr(b'\n', &data[start..]).map_or(data.len(), |i| start + i);
    let bare = end - usize::from(end > start && data[end - 1] == b'\r');
    (bare, end + 1)
}

/// How many lines a file has to print, and the text of the first `room`.
fn search(re: &Regex, data: &[u8], want: &Want, room: usize) -> (usize, Vec<Line>) {
    let hits = Hits {
        re,
        data,
        at: 0,
        alone: false,
    };
    let (mut n, mut text) = (0, Vec::new());
    let mut put = |no, start, end, at: Option<usize>| {
        if n < room {
            text.push(Line {
                no,
                text: cut(&data[start..end], at.unwrap_or(0)),
                hit: at.is_some(),
            });
        }
        n += 1;
    };
    // The first line not printed yet, its number, and how many lines the last match still owes.
    let (mut free, mut no, mut owed) = (0, 1, 0);
    for (start, end, at) in hits {
        while owed > 0 && free < start {
            let (e, next) = line_end(data, free);
            put(no, free, e, None);
            (free, no, owed) = (next, no + 1, owed - 1);
        }
        let mut before = start;
        for _ in 0..want.context {
            if before <= free {
                break;
            }
            before = memchr::memrchr(b'\n', &data[..before - 1]).map_or(0, |i| i + 1);
        }
        no += memchr::memchr_iter(b'\n', &data[free..before]).count();
        while before < start {
            let (e, next) = line_end(data, before);
            put(no, before, e, None);
            (before, no) = (next, no + 1);
        }
        put(no, start, end, Some(at));
        if want.first {
            break;
        }
        (free, no, owed) = (line_end(data, end).1, no + 1, want.context);
    }
    while owed > 0 && free < data.len() {
        let (e, next) = line_end(data, free);
        put(no, free, e, None);
        (free, no, owed) = (next, no + 1, owed - 1);
    }
    (n, text)
}

/// A line as it is printed: whole, or `CUT` characters around the match at byte `at`. Only the
/// bytes near it are decoded: a minified line runs to megabytes.
fn cut(line: &[u8], at: usize) -> String {
    let head = String::from_utf8_lossy(&line[..line.len().min(CUT * 4)]);
    if line.len() <= CUT * 4 && head.chars().count() <= CUT {
        return head.into_owned();
    }
    // From a character's first byte, not the middle of one.
    let from = (at.saturating_sub(CUT * 4)..at)
        .find(|&i| line[i] & 0xC0 != 0x80)
        .unwrap_or(at);
    let lead = String::from_utf8_lossy(&line[from..at]);
    let lead_chars = lead.chars().count();
    if lead_chars < CUT - LEAD {
        let mut s: String = head.chars().take(CUT - 1).collect();
        s.push('…');
        return s;
    }
    let mut s = String::from("…");
    s.extend(lead.chars().skip(lead_chars - LEAD));
    let tail = String::from_utf8_lossy(&line[at..line.len().min(at + CUT * 4)]);
    let mut tail = tail.chars();
    s.extend(tail.by_ref().take(CUT - LEAD - 2));
    if tail.next().is_some() {
        s.push('…');
    }
    s
}
