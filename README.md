<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg">
    <img alt="knowledge" src="assets/banner-light.svg" width="880">
  </picture>
</p>

<!-- A README cannot follow the reader's browser language, but a picture can: the button of a language
     the browser lists lights up (assets/build.ts). here-* names this page's language. -->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/here-dark.svg"><img alt="English" src="assets/badges/here-light.svg" height="34"></picture>
  <a href="i18n/README.tr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/lang-tr-dark.svg"><img alt="Türkçe oku" src="assets/badges/lang-tr-light.svg" height="34"></picture></a>
  <a href="i18n/README.es.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/lang-es-dark.svg"><img alt="Leer en español" src="assets/badges/lang-es-light.svg" height="34"></picture></a>
  <a href="i18n/README.pt.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/lang-pt-dark.svg"><img alt="Ler em português" src="assets/badges/lang-pt-light.svg" height="34"></picture></a>
  <a href="i18n/README.fr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/lang-fr-dark.svg"><img alt="Lire en français" src="assets/badges/lang-fr-light.svg" height="34"></picture></a>
  <a href="i18n/README.de.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/lang-de-dark.svg"><img alt="Auf Deutsch lesen" src="assets/badges/lang-de-light.svg" height="34"></picture></a>
</p>

<!-- Pills and hero: one SVG per theme and language. The unsuffixed files are English;
     i18n/README.<lang>.md uses <name>-<lang>-<theme>.svg. stars and latest are rewritten daily and on
     each release by .github/workflows/badges.yml onto the orphan `badges` branch; the rest are drawn
     by assets/build.ts. downloads joins row one once a release has assets. -->
<p align="center">
  <a href="https://github.com/atlasatakahraman/knowledge"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-dark.svg"><img alt="stars" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-light.svg" height="28"></picture></a>
  <a href="https://github.com/atlasatakahraman/knowledge/tags"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-dark.svg"><img alt="latest version" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="#works-with"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/harnesses-dark.svg"><img alt="harnesses: Claude Code, Codex, OpenCode, Claude App" src="assets/badges/harnesses-light.svg" height="28"></picture></a>
  <a href="#works-with"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/platforms-dark.svg"><img alt="platforms: Windows, Arch" src="assets/badges/platforms-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/prompt-hook-dark.svg"><img alt="prompt hook: ~9.1 ms" src="assets/badges/prompt-hook-light.svg" height="28"></picture></a>
  <a href="docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/guard-dark.svg"><img alt="guard: ~3.0 ms" src="assets/badges/guard-light.svg" height="28"></picture></a>
  <a href="docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/tokens-dark.svg"><img alt="tokens: 83% lower than grep" src="assets/badges/tokens-light.svg" height="28"></picture></a>
  <a href="docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/badges/find-dark.svg"><img alt="knowledge find: 33/33, ~35 ms" src="assets/badges/find-light.svg" height="28"></picture></a>
</p>

<p align="center"><b>Knowledge that grows with you and your agents.</b><br>
Memory and rules for coding agents. Who you are, what you ruled out and what you
decided, loaded into every session of every harness you use.</p>

<!-- Below GitHub's 1012px layout the README column is 294 to 634 wide, too narrow for the 880 hero's
     text: the 318 phone card shows there, at its own size (no width here, or it would stretch). -->
<picture>
  <source media="(max-width: 1011px) and (prefers-color-scheme: dark)" srcset="assets/hero-phone-dark.svg">
  <source media="(max-width: 1011px)" srcset="assets/hero-phone-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg">
  <img alt="Agents forget you. Who you are and how you work load first, whole, in every session. They ignore your rules. A guard on every tool call denies what you ruled out: git push waits for your yes. Nobody writes it down. Sessions, commits and decisions record themselves. Each tool keeps its own memory. Claude Code, Codex, OpenCode and the Claude App share one memory, and it grows with every session." src="assets/hero-light.svg">
</picture>

https://github.com/user-attachments/assets/46e08999-0a29-434b-8e0b-6740268f231c

## What you get

- **An agent that knows you.** Who you are and how you work loads whole at the start of every session,
  in every project.
- **Rules that hold.** You pick them once, in plain words. A guard reads every tool call: a push, a new
  package or a `git reset --hard` waits for your yes.
- **A record nobody has to write.** Each session leaves its daily note, a note for every commit with its
  reason, and the decisions you made.
- **Answers, not searches.** The notes that fit your prompt are there before the agent reads a word, and
  one call to `knowledge find` gets the rest.
- **One memory for every tool.** What Claude Code learned, Codex and OpenCode know too.

It is all plain Markdown in a folder of yours, the *vault*, kept in its own git repository.

## A session, in practice

Real output, with this repository's docs as the vault. Paths are shortened and long answers cut.

**You type a prompt.** The notes that answer it are there before the agent reads a word:

```text
> update knowledge to the newest release

Relevant notes from the knowledge vault (~/knowledge):
- **update** — Test versions (`v0.14.0-rc.1`) are marked as pre-releases, and GitHub never calls one …
- **verify** — …or update.md over an older version. How a release is made and signed: release.md …
- **install** — Then: update.md to update, remove.md to take it out, security.md for signing …
```

**The agent looks something up** in one call, from any folder, instead of grep and a pile of reads:

```text
$ knowledge find "check the signature on a downloaded release"
release — ~/knowledge/20-Knowledge/knowledge/release.md
  …6. Check the signature…
install — ~/knowledge/20-Knowledge/knowledge/install.md
  Each release has one archive per platform, `SHA256SUMS` over them, the maintainer's signature …
verify — ~/knowledge/20-Knowledge/knowledge/verify.md
  …Three checks, each answering a different question: | Check | Answers | Trusts | …
```

**The agent tries something you wanted to be asked about.** The guard answers before the tool runs:

```text
$ npm install zod
ask: dependency-add (never-add-a-dependency-without-asking-first): a new dependency waits for the
owner's yes, after a compared question (Hard-Rules § Dependencies and licensing)
```

**The session ends.** Its daily note, its commits and the decisions it made are written into the
vault, and pushed to your own remote if it has one.

## Install

Paste this into Claude Code, Codex or OpenCode:

```text
Install knowledge for me from https://github.com/atlasatakahraman/knowledge.
Follow its AGENTS.md: get to know me first, then ask me once before you change anything.
```

1. **It gets to know you.** What you build and what you are learning, how you like your answers, where
   finished work goes, when you want tests, which rules you want. Ten questions at most, each with a
   suggestion, and you can skip any of them. It only looks around so far; nothing is changed.
2. **It asks once.** One short summary says what gets downloaded, which folders and settings change,
   what it writes about you and which rules go in. Your yes covers all of it.
3. **It does the work.** It checks the release's signature, checksum and build record before it unpacks
   anything, installs `git`, `gitleaks` and `gh` if they are missing, sets up the vault and ends with a
   health check. It stops only if a check fails, or if it finds something the summary did not say.

On a clean Windows 11 this took 8 to 12 minutes, about 4 of them downloads. Your agent's own permission
prompts still appear, and a GitHub sign-in comes up only if you want a private copy of your vault there.
Rather do it yourself? The steps are under [By hand](#by-hand).

## Works with

| | Memory and rules | When a rule is hit |
|---|---|---|
| **Claude Code** | In every session | The guard asks you, or refuses |
| **Codex** | In every session | The guard refuses, since Codex cannot ask |
| **OpenCode** | In every session | The guard refuses |
| **Claude App** | Finds, reads and writes notes in a chat | No guard: the chat runs no commands |

Releases are built for Windows, macOS and Linux, each for x64 and ARM. It has been run end to end on
Windows and Arch Linux. More in [Every tool, in full](#every-tool-in-full).

## Your data and network

- **The vault is plain Markdown in your own git repository.** Nothing is stored anywhere else but
  the per-machine indexes beside your config, which rebuild from the notes in about a second.
- **No telemetry.** No hook phones a server of ours, and nothing checks for updates on its own.
- **What touches the network:** `git pull` and the records push, to your vault's own remote;
  `fetch`, when you or the agent run it; `update --plan`, when you run it; and the notes written after
  a session, through your agent's own CLI and account.
- **Never read:** your agents' credentials. The engine runs the agent's CLI and lets it sign in itself.

The full list, and what `fetch` refuses: [docs/security.md](docs/security.md).

## Everyday commands

Mostly your agent runs them. These six are worth knowing yourself:

| Command | What it answers or does |
|---|---|
| `knowledge find "<question>"` | What did I write or decide about this? |
| `knowledge graph <note> <note>` | How are these two connected? |
| `knowledge doctor --pretty` | Is everything working? First stop when something seems off |
| `knowledge update --plan` | Is there a new version, and how do I get it? |
| `/knowledge new <kind>` | In a session: write a note, a decision or a plan into the vault |
| `/knowledge-interview` | In a session: go deeper into who you are and what your rules are |

## Make it yours

The install leaves you a small vault that already knows you, and it grows with every session.

### Your first session in a new vault

- **Say more about yourself.** `/knowledge-interview` asks about what is still blank, one subject at a
  time, or open `00-Meta/Identity.md` and write.
- **Change your rules.** Edit `00-Meta/Hard-Rules.md`, then run `knowledge rules lock`.
  `knowledge rules packs` lists the rule groups you could still add.
- **Name the questions the vault must always answer,** in `00-Meta/retrieval-cases.json`. The doctor
  asks them every time, so you hear it when a note can no longer be found.
- **Open the vault in Obsidian if you like.** It shows the notes as linked pages with a graph. Nothing
  here needs it.

## How it works

One native binary, `knowledge`, answers every hook. No hook starts a JavaScript runtime, and the
vault's index is one SQLite file per machine.

- **Session start** imports who you are and your rules whole, pulls the vault, and puts back any
  rule changed without a relock.
- **Each prompt** gets the names of the notes that answer it, with their best passage
  (~9.1 ms).
- **Each tool call** passes the guard first (~3.0 ms): `deny` or `ask` with the rule's id.
- **Session end** writes the daily note, the commit notes and the decisions, then pushes only those
  records.
- **On demand:** `knowledge find` (notes, repo docs, captured output), `knowledge graph` (how notes
  connect), `find --code` and `graph --code` (where a symbol lives and what uses it), and
  `keep` and `fetch` (long output and web pages, stored and searchable).
- **`knowledge doctor`** checks it all in one run: the index, the questions the vault must always
  answer, links, the records, the rules. Silence at session start means healthy.

What each hook writes and when: `template/00-Meta/Hook-Lifecycle.md`. Every verb, with real output:
[docs/verbs.md](docs/verbs.md).

### Rules and the guard

`00-Meta/Hard-Rules.md` stays one note, loaded whole. Each `##` section is a rule group. Each rule is
a bullet that opens with a bold line, and that line's slug is the rule's id. `00-Meta/rules.lock`
(JSON, tracked) holds what the text cannot: each rule's group, kind, enforcement points and the hash
of its whole text, and the guards. Nothing is added to the primed text. You edit the note, then run
`knowledge rules lock`, or let the agent run it: the guard asks you first.

- **The guard** (`hook pre-tool`, on each harness's pre-tool event for shell, edit and MCP calls)
  splits a shell line into segments and words, and answers `deny` or `ask` with the rule's id. It
  reads only `rules.lock`. It prints nothing when it allows, and on a missing or broken lock it
  allows with one stderr line.
- **The backstop** is `githooks/pre-commit`. It runs the repo's own hook, gitleaks, then
  `rules check --staged`, which fails a commit holding a guard's staged names (`package-lock.json`)
  or a Hard-Rules that disagrees with the lock. `setup` sets it in the vault, in this
  repository's checkout and in each checkout a `10-Repos` page names.
- **The restore.** Each session start runs `rules check --restore`. A rule that differs from the
  lock comes back from `HEAD` when `HEAD` matches the lock, and one line says so. Otherwise the
  doctor FAILs until you relock or revert.

**What it cannot stop.** An agent that runs code as you can change any file you can. The guard puts
the plain forms to you: an Edit, `sed -i`, a redirect, `Set-Content`. It cannot judge a wrapper (an
interpreter's `-e`, a substitution, an escape). That case is caught afterwards, by the next
session start's restore and the doctor.

## Why not a memory file

A memory file works until the agent forgets to read it, or reads the copy that belongs to another
folder: Claude Code's own memory is sharded by working directory. Each harness keeps its own, so
what Codex learned never reaches Claude Code. And a rule written in a file is advice; nothing stops
the tool call that breaks it.

Here a hook runs whether or not the agent remembers to. Your rules load whole in every session of
every harness, a guard enforces the ones a command can break, and the records are written by the
hooks, not by the agent's goodwill. Every part has a watcher, because a pipeline like this fails by
going quiet: `template/00-Meta/Why-This-Exists.md`.

## Every tool, in full

The docs call a tool like these a *harness*. "Verified" means a live session on a real install:
Windows (2026-11-23) and Arch (2026-11-25; Claude Code and OpenCode, Codex isn't installed there).
Every adapter's code path also runs in CI on fixture installs.

| Harness | What it gets | Enforcement | Status |
|---|---|---|---|
| Claude Code | Identity and Hard-Rules imported whole into `~/.claude/CLAUDE.md`; the plugin's hooks on nine events; `/knowledge`; the code map (`knowledge find --code`, `graph --code`) | The guard on `PreToolUse` (shell, edit and MCP calls) with deny and ask; the session-start restore; the pre-commit backstop | Verified |
| Codex CLI | The block written whole into `~/.codex/AGENTS.md`; the plugin's hooks on eight events, pinned to the binary's version; `/knowledge` through `~/.agents/skills`; `knowledge` over MCP, the code map included | The guard on `PreToolUse` (`Bash`, `apply_patch`, MCP calls), deny only: an ask rule is a deny, since Codex cannot ask; hooks run only once you review them; restore and backstop | Verified |
| OpenCode | The block in `~/.config/opencode/AGENTS.md`; the shim plugin on eight events, seven of which run the binary; `/knowledge` | The guard in `execute.before` (`shell`, `edit`, `write`, `patch`), deny only; restore and backstop | Verified; its compaction and session-delete events only run in the interactive app and were not reached |
| Claude App, Chat | `knowledge mcp`: `find`, `graph`, `read`, and `note`, which asks before it writes | None: no shell and no hooks, so no tool call of ours to guard | Verified |
| ChatGPT app's Codex | The Codex plugin's hooks, once trusted in the CLI | As Codex; hooks not yet trusted are skipped silently | Built, not verified |
| Any other (`generic`) | The block in a file you name, `knowledge find` and `graph`, and `knowledge note` to write back | None at run time: the rules are text only. The pre-commit backstop still runs in every clone `setup` set | Built, not verified |

How a harness is added: [docs/architecture.md](docs/architecture.md#harnesses).

## Every command

Every command is a verb of one binary, `knowledge`. `knowledge <verb> --help` prints the verb's
usage, when to use it and why, and runs nothing. Every flag, with real output:
[docs/verbs.md](docs/verbs.md).

| Command | Use it when | Why |
|---|---|---|
| `find <query>` | you want what the vault says about X and the MOCs did not answer; `--captures`, `--repo` and `--code` search kept output, repo docs and symbols | one call returns the note and the passage that matched, instead of files read into context |
| `graph <note> [<note>]` | you want how two notes connect, or what uses a symbol (`--code`) | ~25 ms from the index, and no file is read |
| `grep <regex> [<path>]` | you search a checkout or a folder for text; `--glob`, `--context`, `--count`, `--files` and `--json` shape it | a checkout's tracked files, so no `target/` or `node_modules/`; 200 lines at most, and it says what it left out |
| `files <glob> [<path>]` | you want the files whose name matches; `--size` and `--mtime` add a column | the same files `grep` searches, sorted, without starting git |
| `size [<path>]` | you want to know how big a folder is or how many lines files have; `--each` gives a row per path, `--bytes` skips the line count | bytes, files and lines from the files `grep` searches, without `target/` in the sum |
| `time -- <program>` | you want to know how long a command takes; `--vs <program>` times a second one in turn | it runs the command 11 times and starts it directly, without the time a shell adds |
| `keep <label> --q <query>` | a command's output is over ~2,000 chars and you need part of it | only the matching sections reach the context; the rest stays searchable |
| `fetch <url> --q <query>` | you are reading a page whose address you have | Markdown cut to your query; private addresses are refused |
| `code index` · `code duplicate` | you level every code map at once, or check a monorepo commit for copies | symbol answers at zero tokens; a copy is caught before it is two things to maintain |
| `index` | notes changed outside a session, or `find` misses a note you know is there | every reader uses this index; a stale row answers with an old passage |
| `inject <text>` | a prompt brought the wrong notes | it is the prompt hook's own path, run by hand |
| `events <transcript>` | you review what a past session decided | only the turns that matter, not a transcript of megabytes |
| `note log` · `note decision` | your harness runs no hooks, or the capture missed a decision | the same write-back the hooks do |
| `ledger list` · `ledger promote` | the session start says decisions are waiting | a raw capture becomes a decision record, or is ruled out |
| `doctor` | first, whenever something seems off; after setup or an update | the one place that says which part went quiet |
| `rules packs` · `add` · `lock` · `check` · `guard add` | your work changed and a rule group fits it now, you edited Hard-Rules, the rules check failed, or a rule needs enforcing | a rule in a file is advice; a guard on every tool call is enforcement |
| `setup --plan` · `--apply <id>` | a new machine or harness, an update, a rules change | nothing is written before you have read the plan |
| `update --plan` | you choose to check for a new version | no telemetry and no auto-update |
| `config [<key>]` | a script needs the vault path, or a hook uses the wrong folder | one source per machine, no hard-coded paths |
| `records` | the doctor's `auth` check names a failed run; the hooks run it otherwise | records reach your other machine; your own commits wait for your yes |
| `flush` · `compile` | the flush canary fires, or a day was missed; the hooks run both | a session never flushed is never remembered |
| `post-bash --backfill <since>` | you committed in a terminal with no agent | every commit's why-body lands in the vault |
| `hubs` | a new note is not yet reachable from `00-MOC-Root` | the hubs are written from the folders, never by hand |
| `usage` | you want what a month cost, by project or by 5-hour window | read from local transcripts, sent nowhere |
| `mcp` | an app speaks MCP but runs no hooks; `setup` registers it | the same index and code map for apps without a shell |
| `hook <event>` | not by hand: `setup` wires each harness to it | one binary runs every harness on the same vault |
| `--version` | after an install or update, and in a bug report | says whether search (SQLite FTS5) works |

## By hand

The same install without an agent. You need `git`, `gitleaks` and the tool you use, such as Claude Code
(`claude`). After the clone, put the two binaries for your platform, `knowledge` and `knowledge-code`,
into `~/.local/bin`: each release has a signed archive, and [docs/verify.md](docs/verify.md) shows how to check it before you extract it (the
GitHub CLI, `gh`, is for the build record). Then `setup` shows what it would do, and does it:

```bash
git -c advice.detachedHead=false clone --branch v0.14.1 https://github.com/atlasatakahraman/knowledge ~/dev/knowledge
knowledge setup --plan
knowledge setup --apply <id>
```

No archive for your platform? Run `cargo install --path . --locked` inside `~/dev/knowledge`: it
builds both binaries from source in two to three minutes with the Rust toolchain (`rustup`), which
takes the Rust version from the clone.

`--plan` writes nothing. It lists every file it would create or change, for Claude Code and then
every other tool it finds, and its last line is the plan's id. `--apply <id>` refuses if anything
moved since, then writes exactly that plan. A new vault lands at `~/knowledge`; an existing folder can
be adopted instead. Flags, Windows, and every step written out: [docs/install.md](docs/install.md).

## Docs

[Install](docs/install.md) · [verify a release](docs/verify.md) · [update](docs/update.md) ·
[remove](docs/remove.md) · [every verb](docs/verbs.md) · [security](docs/security.md) ·
[troubleshooting](docs/troubleshooting.md) · [benchmark](docs/benchmark.md) ·
[architecture](docs/architecture.md) · [release](docs/release.md), for the maintainer.

## Contributing

How the engine is laid out, its crates, the per-machine config, sync and CI:
[docs/architecture.md](docs/architecture.md). How to work on this repository:
[AGENTS.md](AGENTS.md), second part.

## Third-party tools

Installed from their own upstreams, never vendored here:

- [gitleaks](https://github.com/gitleaks/gitleaks) - MIT. Scans every commit (`githooks/pre-commit`)
  and the records before they are pushed. Without it, nothing is committed.

The fonts drawn into the images (Newsreader, Hanken Grotesk, JetBrains Mono) are SIL OFL 1.1, and
the icons are [Lucide](https://lucide.dev) (ISC).

## License

MIT. See `LICENSE`. The third-party tools above keep their own licences.

Versions up to 0.4.0 were released under GPL-3.0-only and stay available under it; from 0.5.0 on
the skeleton takes no GPL dependency, so the MIT grant stays whole.
