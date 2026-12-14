//! The rule groups of `packs/`, built into this binary: what a new vault's Hard-Rules is made of
//! (`setup --packs`, `--choices`), and what `knowledge rules add` puts into one later. The text
//! comes from here and never through an agent, so it is the reviewed text word for word. One
//! group is one `##` section, which is a pack of the rules note ([`crate::rules`]).
use crate::config::{self, Config};
use crate::rules::{self, Lock, Seed, Unit};
use crate::{Args, Fault, emit, guard, state};
use serde::Deserialize;

/// When a person is offered a group.
#[derive(Clone, Copy, PartialEq)]
enum Offer {
    /// The note's own parts, which are no group: its opening, the preferences, the links.
    Frame,
    Always,
    Suggested,
    OnRequest,
    /// Only to someone whose work has this.
    Fits(&'static str),
}

pub struct Group {
    id: &'static str,
    offer: Offer,
    what: &'static str,
    text: &'static str,
}

macro_rules! group {
    ($id:literal, $offer:expr, $what:literal) => {
        Group {
            id: $id,
            offer: $offer,
            what: $what,
            text: include_str!(concat!("../packs/", $id, ".md")),
        }
    };
}

const PREFERENCES: &str = "preferences";

/// Every group, in the order a note holds them.
#[rustfmt::skip]
const GROUPS: [Group; 17] = [
    group!("head", Offer::Frame, ""),
    group!("conversation", Offer::Always, "talk like a colleague, not like a log, in the person's own language"),
    group!("conversation-tr", Offer::OnRequest, "the same in Turkish, with examples, for someone who speaks it"),
    group!("tooling", Offer::Always, "which search, shell and file tools to use, and when"),
    group!("code", Offer::Suggested, "the least code that solves it, the cause and not the symptom, no drive-by changes"),
    group!("git", Offer::Suggested, "a commit and a push each wait for a yes, commits by area, checks before each"),
    group!("honesty", Offer::Suggested, "ask before guessing, show options and previews, nothing left open in silence"),
    group!("verify", Offer::Suggested, "done means checked: every case, in the real program, with no error in the log"),
    group!("safety", Offer::Always, "deploys, deletions, paid credits and security settings wait for a yes"),
    group!("knowledge", Offer::Always, "how notes and decisions are kept and found"),
    group!("deps", Offer::Suggested, "no new dependency without a compared question and a licence check"),
    group!("process", Offer::OnRequest, "bigger work in stages: a design, a yes, a small proof, a check for each stage"),
    group!("bun", Offer::Fits("JavaScript or TypeScript"), "bun in place of npm, pnpm, yarn and npx"),
    group!("tailwind", Offer::Fits("a web interface with Tailwind"), "name the sources, never let Tailwind find them"),
    group!("shadcn", Offer::Fits("a web interface with shadcn/ui"), "shadcn components first, extended and never forked"),
    group!("preferences", Offer::Frame, ""),
    group!("related", Offer::Frame, ""),
];

impl Group {
    /// The section's heading. The opening has none.
    fn title(&self) -> &'static str {
        let heading = self.text.lines().find_map(|l| l.strip_prefix("## "));
        heading.unwrap_or_default().trim()
    }
}

// ---- the personal choices ------------------------------------------------------------------------

#[derive(Deserialize)]
struct Question {
    id: String,
    question: String,
    answers: Vec<Answer>,
}

#[derive(Deserialize)]
struct Answer {
    id: String,
    label: String,
    text: Vec<String>,
}

/// The answer that takes a name instead of being one, and where the name goes in its text.
const NAMED: &str = "<name>";
const NAME: &str = "{{library}}";

impl Answer {
    /// The start of the rule id this answer makes: all of it, or what comes before the name.
    fn rule(&self) -> String {
        let lead = self.text.concat();
        let lead = lead.strip_prefix("- **").unwrap_or(&lead);
        let end = lead.find("**").into_iter().chain(lead.find(NAME)).min();
        rules::slug(&lead[..end.unwrap_or(lead.len())])
    }
}

fn questions() -> Result<Vec<Question>, Fault> {
    Ok(serde_json::from_str(include_str!("../packs/choices.json"))?)
}

/// One answered question: `landing=main`, and the rule it writes.
struct Said {
    question: String,
    answer: String,
    text: String,
}

/// `landing=main,icons=Lucide`, in the questions' own order.
fn said(list: &str) -> Result<Vec<Said>, Fault> {
    let no = |m: String| Err(Fault::Usage(format!("--choices: {m}")));
    let all = questions()?;
    let mut given: Vec<(&str, &str)> = Vec::new();
    for pair in list.split(',').map(str::trim) {
        let Some((q, a)) = pair.split_once('=') else {
            return no(format!("`{pair}` is not <question>=<answer>"));
        };
        let (q, a) = (q.trim(), a.trim());
        if !all.iter().any(|x| x.id == q) {
            let ids: Vec<&str> = all.iter().map(|x| x.id.as_str()).collect();
            return no(format!("no question `{q}` ({})", ids.join(", ")));
        }
        if given.iter().any(|(had, _)| *had == q) {
            return no(format!("`{q}` is answered twice"));
        }
        given.push((q, a));
    }
    let mut out = Vec::new();
    for q in &all {
        let Some((_, a)) = given.iter().find(|(id, _)| *id == q.id) else {
            continue;
        };
        let Some(answer) = q.answers.iter().find(|x| x.id == *a || x.id == NAMED) else {
            let ids: Vec<&str> = q.answers.iter().map(|x| x.id.as_str()).collect();
            return no(format!("`{}` is {}, not `{a}`", q.id, ids.join(", ")));
        };
        // The name lands in a rule, inside its bold line: nothing that ends the line or the bold,
        // links, or opens a tag.
        let plain = |c: char| c.is_alphanumeric() || " -./@+".contains(c);
        if answer.id == NAMED && (a.is_empty() || a.chars().count() > 60 || !a.chars().all(plain)) {
            return no(format!(
                "`{}` is a name of at most 60 letters, digits, spaces and - . / @ +",
                q.id
            ));
        }
        out.push(Said {
            question: q.id.clone(),
            answer: a.to_string(),
            text: answer.text.join("\n").replace(NAME, a),
        });
    }
    Ok(out)
}

// ---- what a person picked ------------------------------------------------------------------------

/// The groups named in `names`, in the note's order.
fn named<'a>(names: impl Iterator<Item = &'a str>) -> Result<Vec<&'static Group>, Fault> {
    let names: Vec<&str> = names.map(str::trim).collect();
    let is = |g: &&Group, n: &str| g.id == n && g.offer != Offer::Frame;
    if let Some(n) = names.iter().find(|n| !GROUPS.iter().any(|g| is(&g, n))) {
        return Err(Fault::Usage(format!(
            "no rule group `{n}`: `knowledge rules packs` lists them"
        )));
    }
    Ok(GROUPS
        .iter()
        .filter(|g| names.iter().any(|n| is(g, n)))
        .collect())
}

/// A new vault's rules: the core, the groups beside it, and the answers.
pub struct Picked {
    beside: Vec<&'static Group>,
    said: Vec<Said>,
}

impl Picked {
    /// From `--packs` and `--choices`. No `--packs` takes the suggested groups; `none` the core.
    pub fn new(args: &Args) -> Result<Picked, Fault> {
        let beside = match args.get("packs") {
            None => GROUPS
                .iter()
                .filter(|g| g.offer == Offer::Suggested)
                .collect(),
            Some("none") => Vec::new(),
            Some(list) => named(list.split(','))?,
        };
        Ok(Picked {
            beside: beside
                .into_iter()
                .filter(|g| g.offer != Offer::Always)
                .collect(),
            said: args.get("choices").map_or(Ok(Vec::new()), said)?,
        })
    }

    /// The whole note, its dates still `{{today}}`: [`dated`] sets them.
    pub fn note(&self) -> String {
        let parts: Vec<String> = GROUPS
            .iter()
            .filter(|g| {
                matches!(g.offer, Offer::Frame | Offer::Always)
                    || self.beside.iter().any(|b| b.id == g.id)
            })
            .map(|g| match g.id {
                PREFERENCES if !self.said.is_empty() => {
                    format!("## {}\n\n{}", g.title(), bullets(&self.said))
                }
                _ => g.text.trim().to_string(),
            })
            .collect();
        parts.join("\n\n") + "\n"
    }

    /// `code, git beside the core; landing=main`.
    pub fn line(&self) -> String {
        let ids: Vec<&str> = self.beside.iter().map(|g| g.id).collect();
        let groups = match ids.is_empty() {
            true => "the core alone".to_string(),
            false => format!("{} beside the core", ids.join(", ")),
        };
        match answers(&self.said) {
            a if a.is_empty() => groups,
            a => format!("{groups}; {a}"),
        }
    }
}

fn bullets(said: &[Said]) -> String {
    let texts: Vec<&str> = said.iter().map(|s| s.text.as_str()).collect();
    texts.join("\n")
}

fn answers(said: &[Said]) -> String {
    let pairs: Vec<String> = said
        .iter()
        .map(|s| format!("{}={}", s.question, s.answer))
        .collect();
    pairs.join(", ")
}

/// The text with its dates: the logical day, as every note here is dated.
pub fn dated(text: &str, rollover: i64) -> String {
    let day = state::local(state::now_ms() - rollover * 3_600_000);
    text.replace("{{today}}", &state::ymd(&day))
}

/// The lock for rules this file wrote: the groups' ids, `packs/lock.json`'s kinds, and the guards
/// whose rule is there.
pub fn lock(note: &str) -> Result<Lock, Fault> {
    let units = rules::parse(note)?;
    Ok(rules::build(&units, None, &seed(&units)?))
}

/// What [`rules::build`] cannot read from the text, for these units alone.
fn seed(units: &[Unit]) -> Result<Seed, Fault> {
    let mut seed: Seed = serde_json::from_str(include_str!("../packs/lock.json"))?;
    let has = |rule: &str| units.iter().any(|u| u.id == rule);
    seed.rules.retain(|id, _| has(id));
    seed.guards.retain(|g| has(&g.rule));
    seed.packs = GROUPS
        .iter()
        .filter(|g| units.iter().any(|u| u.section == g.title()))
        .map(|g| (g.title().to_string(), g.id.to_string()))
        .collect();
    Ok(seed)
}

// ---- knowledge rules packs -----------------------------------------------------------------------

/// Every group and question, and which this vault has. It works before there is a vault: an
/// agent reads it to hold the first interview.
pub fn list(args: &Args) -> Result<u8, Fault> {
    let lock = config::load()
        .ok()
        .and_then(|cfg| rules::read_lock(&cfg.abs_of(rules::LOCK)).ok().flatten());
    let here = |g: &Group| {
        let packs = lock.as_ref().map(|l| &l.packs)?;
        Some(packs.iter().any(|p| p.section == g.title()))
    };
    let all = questions()?;
    let answered = |q: &Question| lock.as_ref().map(|l| is_answered(q, l));
    let groups = GROUPS.iter().filter(|g| g.offer != Offer::Frame);
    if args.has("json") {
        let groups: Vec<_> = groups
            .map(|g| {
                let (offer, fits) = match g.offer {
                    Offer::Frame | Offer::Always => ("always", None),
                    Offer::Suggested => ("suggested", None),
                    Offer::OnRequest => ("on request", None),
                    Offer::Fits(what) => ("when it fits", Some(what)),
                };
                serde_json::json!({
                    "id": g.id, "section": g.title(), "offer": offer, "fits": fits,
                    "what": g.what, "bytes": g.text.len(), "here": here(g),
                })
            })
            .collect();
        let questions: Vec<_> = all
            .iter()
            .map(|q| {
                let answers: Vec<_> = q
                    .answers
                    .iter()
                    .map(|a| serde_json::json!({ "id": a.id, "label": a.label }))
                    .collect();
                serde_json::json!({
                    "id": q.id, "question": q.question, "answers": answers, "here": answered(q),
                })
            })
            .collect();
        let out = serde_json::json!({ "groups": groups, "questions": questions });
        emit(&(serde_json::to_string_pretty(&out)? + "\n"));
        return Ok(0);
    }
    let mark = |here: Option<bool>| if here == Some(true) { "in" } else { "" };
    let mut out = String::from("groups\n");
    for g in groups {
        let when = match g.offer {
            Offer::Frame | Offer::Always => "always in".to_string(),
            Offer::Suggested => "suggested".to_string(),
            Offer::OnRequest => "on request".to_string(),
            Offer::Fits(what) => format!("for {what}"),
        };
        out.push_str(&format!(
            "  {:<3} {:<16} {} ({when})\n",
            mark(here(g)),
            g.id,
            g.what
        ));
    }
    out.push_str("questions\n");
    for q in &all {
        let ids: Vec<&str> = q.answers.iter().map(|a| a.id.as_str()).collect();
        out.push_str(&format!(
            "  {:<3} {}={}: {}\n",
            mark(answered(q)),
            q.id,
            ids.join("|"),
            q.question
        ));
    }
    out.push_str(match lock {
        Some(_) => {
            "`in`: this vault has it. knowledge rules add <group>... [--choices <question>=<answer>,...]\n"
        }
        None => {
            "no vault yet: knowledge setup --plan --packs <group>,... --choices <question>=<answer>,...\n"
        }
    });
    emit(&out);
    Ok(0)
}

fn is_answered(q: &Question, lock: &Lock) -> bool {
    q.answers.iter().any(|a| {
        let start = a.rule();
        let free = a.id == NAMED;
        lock.rules
            .iter()
            .any(|r| r.id == start || free && r.id.starts_with(&start))
    })
}

// ---- knowledge rules add -------------------------------------------------------------------------

/// Adds groups and answers to this vault's rules. All of it or nothing: every refusal comes
/// before the first write. Only what this wrote is stamped, so it can never approve an edit
/// someone else made to the note.
pub fn add(cfg: &Config, args: &Args) -> Result<u8, Fault> {
    let groups = named(args.words[1..].iter().flat_map(|w| w.split(',')))?;
    let said = args.get("choices").map_or(Ok(Vec::new()), said)?;
    if groups.is_empty() && said.is_empty() {
        return Err(Fault::Usage(
            "rules add takes a group or --choices: `knowledge rules packs` lists them".into(),
        ));
    }
    let old = rules::need_lock(cfg)?;
    asked(&old)?;
    let path = cfg.abs_of(rules::RULES);
    let before = rules::read(&path)?;
    let differs = rules::diff(&rules::parse(&before)?, &old);
    if !differs.is_empty() {
        return Err(Fault::Usage(format!(
            "{} differs from {}: {}. Nothing is added to it until the owner has run `knowledge rules lock` or put it back",
            rules::RULES,
            rules::LOCK,
            rules::few(&differs)
        )));
    }
    for g in &groups {
        if old
            .packs
            .iter()
            .any(|p| p.section == g.title() || p.id == g.id)
        {
            return Err(Fault::Usage(format!(
                "`{}` is in these rules already (§ {})",
                g.id,
                g.title()
            )));
        }
    }
    for q in &questions()? {
        if said.iter().any(|s| s.question == q.id) && is_answered(q, &old) {
            return Err(Fault::Usage(format!(
                "`{}` is answered already: change that rule in {} by hand, then `knowledge rules lock`",
                q.id,
                rules::RULES
            )));
        }
    }

    let mut text = before;
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    for g in &groups {
        let at = [PREFERENCES, "related"]
            .iter()
            .find_map(|id| section(&text, title_of(id)))
            .map_or(text.len(), |(at, _)| at);
        insert(&mut text, at, &dated(g.text.trim(), cfg.rollover), eol);
    }
    if !said.is_empty() {
        answer(&mut text, &dated(&bullets(&said), cfg.rollover), eol);
    }

    // A rule of the same name in another section stops here, in `parse`.
    let units = rules::parse(&text)?;
    let fresh: Vec<Unit> = units
        .iter()
        .filter(|u| !old.rules.iter().any(|r| r.id == u.id))
        .cloned()
        .collect();
    let mut seed = seed(&fresh)?;
    if let Some(g) = seed
        .guards
        .iter()
        .find(|g| old.guards.iter().any(|o| o.id == g.id))
    {
        return Err(Fault::Usage(format!(
            "a guard `{}` is in {} already, and no verb replaces a guard",
            g.id,
            rules::LOCK
        )));
    }
    let added = std::mem::take(&mut seed.guards);
    let mut lock = rules::build(&units, Some(&old), &seed);
    lock.guards.extend(added.iter().cloned());
    std::fs::write(&path, &text).map_err(|e| Fault::io(&path, e))?;
    rules::write_lock(cfg, &lock)?;

    let mut what: Vec<String> = groups.iter().map(|g| g.id.to_string()).collect();
    if !said.is_empty() {
        what.push(answers(&said));
    }
    emit(&format!(
        "rules: added {} ({} rules, {} guards). Guards work from now on, the text from the next session\n",
        what.join(", "),
        fresh.iter().filter(|u| !u.is_preamble()).count(),
        added.len()
    ));
    Ok(0)
}

/// Refuses where no guard would have asked for this very command: in a vault made before the verb
/// was, an agent could otherwise change the rules with no question.
fn asked(lock: &Lock) -> Result<(), Fault> {
    if guard::asks(lock, "knowledge rules add").is_some() {
        return Ok(());
    }
    let rule = guard::asks(lock, "knowledge rules lock")
        .map_or("never-move-primed-content-behind-a-link", |g| {
            g.rule.as_str()
        });
    Err(Fault::Usage(format!(
        "no guard asks before `knowledge rules add` here, so an agent could change the rules without a yes. Add one, once:\n  knowledge rules guard add --rule {rule} --action ask --reason \"the rules change only on the owner's yes\" --words \"knowledge rules add\""
    )))
}

fn title_of(id: &str) -> &'static str {
    GROUPS.iter().find(|g| g.id == id).map_or("", |g| g.title())
}

/// Where the section of this title starts and ends in the note, by [`rules::parse`]'s own split:
/// a `## ` inside a code fence is no heading.
fn section(text: &str, title: &str) -> Option<(usize, usize)> {
    let (mut at, mut start, mut fence) = (0, None, false);
    for line in text.split_inclusive('\n') {
        if !fence && let Some(h) = line.strip_prefix("## ") {
            if let Some(start) = start {
                return Some((start, at));
            }
            if h.trim() == title {
                start = Some(at);
            }
        }
        if line.trim_start().starts_with("```") {
            fence = !fence;
        }
        at += line.len();
    }
    start.map(|s| (s, at))
}

/// `block` at `at`, a blank line on both sides, in the note's own line endings. What is there
/// keeps its bytes.
fn insert(text: &mut String, at: usize, block: &str, eol: &str) {
    let before = text[..at].replace('\r', "");
    let gap = match before {
        b if b.is_empty() || b.ends_with("\n\n") => String::new(),
        b if b.ends_with('\n') => eol.to_string(),
        _ => eol.repeat(2),
    };
    let after = if at < text.len() { eol } else { "" };
    let block = block.replace('\n', eol);
    text.insert_str(at, &format!("{gap}{block}{eol}{after}"));
}

/// The answers into § Working preferences: in place of the blank a new vault has there, else
/// after its last line. A note without that section gets it, before § Related.
fn answer(text: &mut String, bullets: &str, eol: &str) {
    let title = title_of(PREFERENCES);
    let Some((start, end)) = section(text, title) else {
        let at = section(text, title_of("related")).map_or(text.len(), |(at, _)| at);
        return insert(text, at, &format!("## {title}\n\n{bullets}"), eol);
    };
    let bullets = bullets.replace('\n', eol);
    let body = text[start..end].trim_end();
    let blank = GROUPS
        .iter()
        .filter(|g| g.id == PREFERENCES)
        .find_map(|g| g.text.lines().find(|l| l.starts_with("<!--")))
        .and_then(|b| body.find(b).map(|i| (start + i, start + i + b.len())));
    match blank {
        Some((from, to)) => text.replace_range(from..to, &bullets),
        None => {
            let gap = if body.contains('\n') { 1 } else { 2 };
            let at = start + body.len();
            text.insert_str(at, &format!("{}{bullets}", eol.repeat(gap)));
        }
    }
}
