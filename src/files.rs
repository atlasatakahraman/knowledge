//! `knowledge files <glob> [path...]`: the files whose name matches, from the set `grep` searches.
use crate::glob::Globs;
use crate::state::{self, J, obj};
use crate::tree::{self, Item, Notes};
use crate::{Args, Fault, PATTERN, emit};

pub const USAGE: &str =
    "knowledge files <glob> [path...] [--size] [--mtime] [--limit N] [--all] [--json]";

pub fn run(raw: &[String]) -> Result<u8, Fault> {
    let args = Args::strict(raw, &["limit"], &["size", "mtime", "all", "json"], PATTERN)?;
    let Some((glob, paths)) = args.words.split_first() else {
        return Err(Fault::Usage(USAGE.into()));
    };
    let limit = tree::limit(&args)?;
    let globs = Globs::new(std::iter::once(glob.as_str()))?;
    let notes = Notes::default();
    let found = tree::each(
        paths,
        args.has("all"),
        false,
        &globs,
        &notes,
        &Vec::new,
        &|f: &Item, mine: &mut Vec<Item>| mine.push(f.clone()),
    )?;
    let mut found: Vec<Item> = found.into_iter().flatten().collect();
    found.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    let (size, mtime) = (args.has("size"), args.has("mtime"));
    let shown = found.iter().take(limit);
    if args.has("json") {
        let items = shown.map(|f| {
            let mut o = obj([("path", J::s(&f.path))]);
            if size {
                o.set("size", J::n(f.size as i64));
            }
            if mtime {
                o.set("mtime", J::s(state::iso(f.mtime / 1_000_000)));
            }
            o
        });
        emit(&tree::json(J::Arr(items.collect())));
    } else {
        let mut out = String::new();
        for f in shown {
            if size {
                out.push_str(&format!("{}\t", f.size));
            }
            if mtime {
                let t = state::local(f.mtime / 1_000_000);
                out.push_str(&format!("{} {}\t", state::ymd(&t), state::hm(&t)));
            }
            out.push_str(&tree::safe(&f.path));
            out.push('\n');
        }
        emit(&out);
    }
    if found.len() > limit {
        eprintln!("+{} more files (--limit 0 for all)", found.len() - limit);
    }
    notes.print(!found.is_empty());
    Ok(u8::from(found.is_empty()))
}
