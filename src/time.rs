//! `knowledge time -- <program>`: how long a command takes, over several runs, started directly. A
//! shell's loop around a program adds its own ~30 ms a run on Windows, three times what a short
//! program takes.
use crate::state::{self, J, obj};
use crate::tree::{json, safe};
use crate::{Args, Fault, PATTERN, emit};
use std::io::Read;
use std::path::PathBuf;
use std::process::{ChildStderr, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

pub const USAGE: &str = "knowledge time [-n N] [--warmup W] [--json] -- <program> [argument...] \
[--vs <program> [argument...]]";

/// Without `-n`: this many runs, or as many as start within `ENOUGH`, and never under `FEWEST`.
const RUNS: usize = 10;
const FEWEST: usize = 3;
const ENOUGH: Duration = Duration::from_secs(10);
/// How much of a failed run's stderr is shown.
const TAIL: usize = 2000;

/// A command, and what its runs gave.
struct Timed<'a> {
    program: PathBuf,
    args: &'a [String],
    runs: Vec<(Duration, Option<i32>)>,
    /// The first run that failed: its exit code and the end of its stderr.
    failed: Option<(Option<i32>, String)>,
}

pub fn run(raw: &[String]) -> Result<u8, Fault> {
    let usage = || Fault::Usage(USAGE.into());
    let at = raw.iter().position(|a| a == "--").ok_or_else(usage)?;
    let args = Args::strict(&raw[..at], &["n", "warmup"], &["json"], PATTERN)?;
    if let Some(w) = args.words.first() {
        return Err(Fault::Usage(format!(
            "{w}: the command goes after --\n{USAGE}"
        )));
    }
    let wanted: Option<usize> = args.get("n").map(|_| args.num("n", 0)).transpose()?;
    let warmups: usize = args.num("warmup", 1)?;
    if wanted == Some(0) {
        return Err(Fault::Usage("-n: at least 1".into()));
    }
    let commands: Vec<&[String]> = raw[at + 1..].split(|a| a == "--vs").collect();
    if commands.len() > 2 || commands.iter().any(|c| c.is_empty()) {
        return Err(usage());
    }
    let mut timed = Vec::new();
    for c in commands {
        timed.push(Timed {
            program: program(&c[0])?,
            args: &c[1..],
            runs: Vec::new(),
            failed: None,
        });
    }
    // A child of the command may outlive this process; it must not hold the caller's pipe open.
    #[cfg(windows)]
    crate::win::stdio_not_inherited();

    for _ in 0..warmups {
        for t in &mut timed {
            t.once()?;
        }
    }
    // In turn: the machine's load drifts, and this way it drifts for both.
    loop {
        let mut ran = false;
        for t in &mut timed {
            let spent: Duration = t.runs.iter().map(|r| r.0).sum();
            let n = t.runs.len();
            if n < wanted.unwrap_or(RUNS) && (wanted.is_some() || n < FEWEST || spent < ENOUGH) {
                let run = t.once()?;
                t.runs.push(run);
                ran = true;
            }
        }
        if !ran {
            break;
        }
    }

    if args.has("json") {
        let commands = timed.iter().map(|t| t.as_json(warmups)).collect();
        emit(&json(obj([("commands", J::Arr(commands))])));
    } else {
        emit(&table(&timed, warmups));
    }
    for t in &timed {
        if let Some((code, stderr)) = &t.failed {
            eprintln!("{} ended with {}", t.shown(), exit(*code));
            for line in stderr.lines() {
                eprintln!("  {}", safe(line));
            }
        }
    }
    Ok(u8::from(timed.iter().any(|t| t.failed.is_some())))
}

/// The program a shell here would start, by its full path. Windows itself looks in System32 before
/// PATH, where `sort` and `find` are other programs than Git's.
fn program(name: &str) -> Result<PathBuf, Fault> {
    let path = state::which(name).ok_or_else(|| {
        Fault::Usage(if std::path::Path::new(name).is_dir() {
            format!("{name}: a folder, not a program")
        } else {
            format!("{name}: not found, or not a program")
        })
    })?;
    let batch =
        |e: &std::ffi::OsStr| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat");
    if cfg!(windows) && path.extension().is_some_and(batch) {
        return Err(Fault::Usage(format!(
            "{}: a batch file runs only inside a shell, and this verb starts none: time the program it starts",
            path.display()
        )));
    }
    Ok(path)
}

impl Timed<'_> {
    /// One run: from before its start to its exit, not to the end of its output, which a child it
    /// left running can hold open.
    fn once(&mut self) -> Result<(Duration, Option<i32>), Fault> {
        let mut c = Command::new(&self.program);
        arguments(&mut c, self.args);
        c.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let start = Instant::now();
        let mut child = c.spawn().map_err(|e| Fault::io(&self.program, e))?;
        // Read, not thrown away at the door: `rg` and `fd` do less when nobody reads.
        let tail = drain(child.stdout.take(), child.stderr.take());
        let status = child.wait().map_err(|e| Fault::io(&self.program, e))?;
        let took = start.elapsed();
        if !status.success() && self.failed.is_none() {
            let end = tail.recv_timeout(Duration::from_millis(500));
            self.failed = Some((status.code(), end.unwrap_or_default()));
        }
        Ok((took, status.code()))
    }

    /// The command as it was started, on one line.
    fn shown(&self) -> String {
        let mut s = self.program.display().to_string();
        for a in self.args {
            s.push(' ');
            s.push_str(a);
        }
        safe(&s)
    }

    /// The shortest, middle and longest run, in milliseconds.
    fn spread(&self) -> [f64; 3] {
        let mut ms: Vec<f64> = self.runs.iter().map(|r| millis(r.0)).collect();
        ms.sort_by(f64::total_cmp);
        let n = ms.len();
        [ms[0], (ms[(n - 1) / 2] + ms[n / 2]) / 2.0, ms[n - 1]]
    }

    fn as_json(&self, warmups: usize) -> J {
        let ms = |v: f64| {
            let v = serde_json::Number::from_f64((v * 1000.0).round() / 1000.0);
            v.map_or(J::Null, J::Num)
        };
        let code = |c: Option<i32>| c.map_or(J::Null, |c| J::n(c.into()));
        let [min, median, max] = self.spread();
        let runs = self
            .runs
            .iter()
            .map(|(d, c)| obj([("ms", ms(millis(*d))), ("exit", code(*c))]));
        obj([
            ("program", J::s(self.program.to_string_lossy())),
            ("args", J::Arr(self.args.iter().map(J::s).collect())),
            ("min", ms(min)),
            ("median", ms(median)),
            ("max", ms(max)),
            ("warmups", J::n(warmups as i64)),
            ("runs", J::Arr(runs.collect())),
        ])
    }
}

fn millis(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn exit(code: Option<i32>) -> String {
    code.map_or_else(|| "a signal".into(), |c| format!("exit code {c}"))
}

/// Both outputs are read to their end on threads nobody waits for. What comes back is the end of
/// stderr, once it is closed.
fn drain(out: Option<ChildStdout>, err: Option<ChildStderr>) -> Receiver<String> {
    fn last(mut from: impl Read) -> Vec<u8> {
        let (mut buf, mut end) = (vec![0; 64 << 10], Vec::new());
        while let Ok(n @ 1..) = from.read(&mut buf) {
            end.extend_from_slice(&buf[n.saturating_sub(TAIL)..n]);
            end.drain(..end.len().saturating_sub(TAIL));
        }
        end
    }
    let (done, tail) = channel();
    std::thread::spawn(move || out.map(last));
    std::thread::spawn(move || {
        let end = err.map(last).unwrap_or_default();
        let _ = done.send(String::from_utf8_lossy(&end).into_owned());
    });
    tail
}

#[cfg(not(windows))]
fn arguments(c: &mut Command, args: &[String]) {
    c.args(args);
}

/// A program of Git's, started from a Windows one, expands `*.txt` and takes quotes out of its
/// command line itself, unless an argument is in double quotes. So every one it would change is
/// quoted; any other program reads the two forms as the same.
#[cfg(windows)]
fn arguments(c: &mut Command, args: &[String]) {
    use std::os::windows::process::CommandExt;
    for a in args {
        let special = |c: char| c.is_whitespace() || "\"'*?[]{}~@`$&|<>^();!#".contains(c);
        if !a.is_empty() && !a.contains(special) {
            c.raw_arg(a);
            continue;
        }
        // Windows' own rule: the backslashes before a quote are doubled, and the quote has one.
        let (mut out, mut slashes) = (String::from('"'), 0);
        for ch in a.chars() {
            match ch {
                '\\' => slashes += 1,
                '"' => {
                    out.extend(std::iter::repeat_n('\\', slashes + 1));
                    slashes = 0;
                }
                _ => slashes = 0,
            }
            out.push(ch);
        }
        out.extend(std::iter::repeat_n('\\', slashes));
        out.push('"');
        c.raw_arg(out);
    }
}

fn table(timed: &[Timed<'_>], warmups: usize) -> String {
    let mut out = String::from("    min ms  median ms     max ms  runs  warm-ups  exit\n");
    for t in timed {
        let [min, median, max] = t.spread();
        let mut codes: Vec<Option<i32>> = t.runs.iter().map(|r| r.1).collect();
        codes.sort_unstable();
        codes.dedup();
        let codes: Vec<String> = codes
            .iter()
            .map(|c| c.map_or_else(|| "signal".into(), |c| c.to_string()))
            .collect();
        out.push_str(&format!(
            "{min:>10.2} {median:>10.2} {max:>10.2} {:>5} {warmups:>9}  {:>4}  {}\n",
            t.runs.len(),
            codes.join(","),
            t.shown()
        ));
    }
    out
}
