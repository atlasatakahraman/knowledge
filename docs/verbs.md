# Verbs

Every command is a verb of one binary, `knowledge`; the code verbs are handed to `knowledge-code`
beside it. `knowledge` with no verb prints the full usage. `knowledge <verb> --help` prints one
verb's usage, when to use it and why, and runs nothing: `--help` or `-h` anywhere in the arguments
stops the verb. The outputs below are from a vault made by `setup --from-template` (Windows; the
vault shown as `~/knowledge`).

## Find and read

```
$ knowledge find "retrieval tiers"
Retrieval-Protocol — ~/knowledge/00-Meta/Retrieval-Protocol.md
  …follow a name into tier 1 or 4 | free | | 1 | `00-MOC-Root.md` → the `00-MOC-*.md` it points to → the note | "where is X…
CLAUDE — ~/knowledge/CLAUDE.md
  ``` injected notes -> 00-MOC-Root.md -> knowledge find -> knowledge graph -> raw Read (last resort) ``` Tier 0 is the notes the `UserPromptSubmit` hook injects. They are vault…
00-MOC-Root — ~/knowledge/00-Meta/00-MOC-Root.md
  **Start here.** Tier 1 of the [[Retrieval-Protocol]]. If the answer isn't reachable from this page in two hops, the vault has a gap: fix…

$ knowledge graph Hard-Rules
Hard-Rules — ~/knowledge/00-Meta/Hard-Rules.md
links to (4): 00-MOC-Root, Conventions, Identity, Retrieval-Protocol
linked from (7): 00-MOC-Root, Conventions, Hook-Lifecycle, Identity, Retrieval-Protocol, Why-This-Exists, CLAUDE
```

| Verb | What it does | When, and why |
|---|---|---|
| `knowledge find <words> [--limit n] [--json]` | ranked notes, each with its best passage | what the vault says about X, once the MOCs did not answer: one call instead of files read into context |
| `knowledge find <words> --captures \| --repo [<name>]` | what `keep` and `fetch` stored, or the checkouts' docs | re-querying output you kept, or a repo's docs, without reading them again |
| `knowledge graph <note> [<note>] \| <note> --text` | a note's links in and out, the shortest path between two, or the note's text | how two notes connect, before reading them one by one: ~25 ms, no file read |
| `knowledge find <symbol> --code [--repo <name>]` | where a symbol is defined, one line each: `repo path:line kind signature` | where a function or type lives, at zero tokens, instead of a grep across the checkout |
| `knowledge graph <symbol> [<symbol>] --code [--repo <name>]` | what uses a symbol and what it uses, or the chain of uses between two (at most 4 hops) | what a change would touch, before you make it |
| `knowledge code index [<repo>\|--all] [--rebuild]` | brings a checkout's code map level by hand: only changed files are parsed | to level every map at once or rebuild a broken one; `find` and `graph --code` level a map on their own |
| `knowledge code duplicate [--staged] [<repo>]` | a new or changed definition whose body matches another's, or whose name a sibling app under `apps/` defines; warns, exits 0 | before a commit in a monorepo: a copy is caught before it is two things to maintain |
| `knowledge grep <regex> [<path>…] [--glob <glob>]… [--context n] [--count \| --files] [--limit n] [--all] [--json]` | the lines that match in a checkout's tracked files, or in a folder: `path:line: text`, sorted ([how it decides](#search-a-checkout)) | any text a symbol search does not cover: a string, a config key, a pattern in a log |
| `knowledge files <glob> [<path>…] [--size] [--mtime] [--limit n] [--all] [--json]` | the files whose name matches, from the same set | where a file is, or what a folder holds, without `find` walking `node_modules/` |
| `knowledge size [<path>…] [--each] [--bytes] [--glob <glob>]… [--limit n] [--all] [--json]` | bytes, files and lines from the same set, a row per file type, or per named path with `--each` ([what it counts](#size-and-time)) | how big a folder is or how long files are: what `wc -l` and `du -sh` answer, without `target/` in the sum |
| `knowledge time [-n n] [--warmup n] [--json] -- <program> [<argument>…] [--vs <program> [<argument>…]]` | **runs the command 11 times** and prints the shortest, middle and longest run ([how it runs](#size-and-time)) | how long a command takes, or which of two is faster: a shell's loop adds its own start to every run |
| `knowledge keep <label> [--q <words>]…` | stores stdin and prints only the sections the queries match, 2,000 chars at most | output over ~2,000 chars when you need part of it; shorter output is cheaper read whole |
| `knowledge fetch <url> [--q <words>]…` | one page as Markdown, stored and answered the way `keep` answers; what it refuses: [security.md](security.md) | a page whose address you have: Markdown cut to your query, and no request to your own network |
| `knowledge inject <prompt>` | what the prompt hook would add to a prompt | a prompt brought the wrong notes: the hook's own path, run by hand |
| `knowledge events <transcript.jsonl> [--json]` | a session's decisions, constraints, plans and refusals | what a past session decided, without opening a transcript of megabytes |
| `knowledge mcp` | an MCP server on stdio with four tools: `find`, `graph`, `read` (read-only) and `note`; `find` and `graph` take `code: true` for the code map | an app that speaks MCP but runs no hooks; `setup` registers it |

## Search a checkout

```
$ knowledge grep "enum Fault" src --context 1
src/lib.rs-53- #[derive(Debug)]
src/lib.rs:54: pub enum Fault {
src/lib.rs-55-     Io(String, std::io::Error),

$ knowledge files "[uv]*.rs" --size
7581	src/update.rs
19279	src/usage.rs
13481	src/vault.rs
```

- **Which files.** In a checkout, the files git tracks. A new file is found once it is added, or with
  `--all`, which reads everything but `.git`. A named folder that holds no tracked file is walked, as a
  folder outside any checkout is. The walk leaves out `node_modules`, `target`, `.next` and `dist`, and
  says which on stderr; name one of them and it is read whole. A checkout met on a walk gives its own
  tracked files. Symlinks are not followed. A file counts once, however many named folders hold it.
- **Case.** A pattern or glob with no capital letter matches any case, and one with a capital that
  case only. `(?i)` and `(?-i)` in front of a pattern force it. A letter after `\` does not count.
- **A match is inside one line.** The syntax is Rust's `regex`: no backreference, no look-around.
- **Coming from `grep -rn`.** "Or" is a bare `|`: `\|` is the character itself, and a search that finds
  nothing with one in its pattern says so on stderr. `-r`, `-n` and `-E` are always on, `-i` is `(?i)`, `-l` is
  `--files`, `-c` is `--count`, `-A`, `-B` and `-C` are `--context`, `--include` is `--glob`, and `--exclude`
  is `--glob '!…'`. `-o`, `-v` and `-P` are only in `rg`. A refused switch names its own.
- **Globs.** `*` and `?` stay inside one folder, `**` crosses folders, and `[a-z]`, `[!a]` and `{a,b}`
  work. Without a `/` the glob is the file's name in any folder, with one it is the path under the named
  folder. `--glob '!x'` leaves `x` out, and when `x` is a folder, everything in it.
- **Limits.** 200 lines, or `--limit n`, with 0 for all. How many more there are goes to stderr, so
  `$(knowledge files …)` holds only paths. A line is cut to 200 characters around its match. Text
  files over 64 MB are read only when named.
- **Exit code.** 0 found, 1 nothing found, 2 a fault: a bad pattern, an unknown switch, a missing path.
  `--` ends the switches: `knowledge grep -- --json`.
- **Git Bash on Windows** rewrites an argument that starts with `/` into Git's own folder, for every
  program. `/repos/` gets its `/` back. `//x` arrives as `/x`, and `/c/x` as `C:/x`: write those as
  `[/]c/x`.

## Size and time

```
$ knowledge size --each src docs README.md
 bytes      size  files  lines
710399  693.7 KB     43  19253  src
 83984   82.0 KB     10   1424  docs
 20150   19.7 KB      1    282  README.md

$ knowledge time -n 20 -- git --version --vs sort --version
    min ms  median ms     max ms  runs  warm-ups  exit
     32.32      33.68      37.65    20         1     0  C:\Program Files\Git\mingw64\bin\git.exe --version
     16.91      17.82      21.68    20         1     0  C:\Program Files\Git\usr\bin\sort.exe --version
```

**`size`**

- **What it counts.** The files `grep` and `files` see, largest row first, then a total. With `--each`
  there is no total, since one named path can be inside another.
- **Bytes** are the files' lengths, not the disk blocks `du` adds up, and 1 KB is 1,024. A file with two
  names (a hard link) counts twice.
- **Lines** are the ones `grep` numbers: a last line without a newline counts, so such a file has one
  more than `wc -l` says. A binary file has none. `--bytes` leaves the column out and opens no file, about
  ten times faster on a large tree.

**`time`**

- **The command really runs**, once to warm up and 10 times for the clock. Without `-n` it stops after 10
  seconds, once it has 3 runs. It sets no time limit: put `timeout 60` in front for that.
- **It is started directly,** with no shell and an empty stdin: the program your `PATH` names, whose full
  path is printed. For a pipe or a shell's own command, time `bash -c '…'`. A batch file (`.cmd`, `.bat`) is
  refused, because only a shell runs one.
- **The clock** goes from before the start to the program's exit. The output is read and dropped; when a
  run fails, the end of its stderr is shown once.
- **`--vs`** times a second command, the two turn by turn, so a busy moment reaches both.
- **Exit code.** 0 when every run ended with 0, 1 when one did not, 2 a fault: no such program.
- **On Windows** a program starts in about half the time while a copy of it already runs. To compare two
  builds, keep one copy of each open. An argument `\\*` reaches one of Git's programs as `\*`.

## Write back

```
$ knowledge note log "tried the fixture"
added to ~/knowledge/30-Sessions/2026/11/2026-11-24.md

$ knowledge note decision "keep the vault private" --question "public vault?"
added to ~/knowledge/50-Ops/decisions.jsonl

$ knowledge ledger list
manual:1795517391312
  Q: public vault?
  A: keep the vault private

1 unpromoted
```

| Verb | What it does | When, and why |
|---|---|---|
| `knowledge note log <text>` | one bullet in today's session note (the day rolls over at `rolloverHour`), indexed at once | a harness that runs no hooks: the same write-back the hooks do |
| `knowledge note decision <text> [--question <q>] [--promoted <path>]` | one line in the decision ledger: the write-back for a harness with no hooks | a decision the capture missed, or one made where no hook runs |
| `knowledge ledger list` | the captured decisions not yet promoted to a note | the session start says decisions are waiting |
| `knowledge ledger promote <src> <path\|not-a-decision>` | marks one promoted, to the note that records it, or as not a decision | after writing its decision record, so the ledger does not pile up unread |

## Health

```
$ knowledge doctor --only links,pointers --pretty
knowledge doctor  PASS  2026-11-24T10:49:51.520Z

  PASS  links
          broken: 0
          allowedForward: 0
  PASS  pointers
          pointers: 0
          dead: 0
```

| Verb | What it does | When, and why |
|---|---|---|
| `knowledge doctor [--pretty] [--repair] [--record] [--only <id,…>]` | retrieval health, zero tokens: the index, the vault's own questions, links, pointers, priming, rules, sync, the tracked-file list; `--repair` rebuilds what is derived | first, whenever something seems off, and after setup or an update: a pipeline like this fails by going quiet |
| `knowledge doctor --only portable [--json]` | names and paths that break on the other OS | before a commit meant for both boots |
| `knowledge doctor budget [<transcript>] [--json]` | what a session's start cost, by source, and listings unused in 30 days | a session start feels heavy: it names what to trim |
| `knowledge doctor profile <note>` | the per-project settings that leave unlisted connectors off | a project loads connectors it never uses |
| `knowledge index [--rebuild] [<note>…]` | brings the index level with the vault: only changed notes are read | notes changed outside a session, or `find` misses a note you know is there |
| `knowledge index --check [--json]` | notes on disk against rows: ghosts, missing, stale | to see the drift without writing anything |
| `knowledge index --repo <checkout>` | a checkout's `docs/`, `CLAUDE.md` and `README.md` into the repo-docs index | a checkout changed outside a session; the post-edit hook keeps it level otherwise |

## Rules

| Verb | What it does | When, and why |
|---|---|---|
| `knowledge rules list [--json] \| kernel` | the rule groups, rules and guards in the lock; the rules that are code, not text | what is enforced, and by what |
| `knowledge rules check [--staged] [--restore]` | Hard-Rules against the lock; the staged copy and the guards' backstops; a changed rule back from `HEAD` | the doctor's rules check fails: the lock shows any edit that did not go through you |
| `knowledge rules lock [--seed <file>]` | re-stamps the lock after you edit Hard-Rules | after every Hard-Rules edit you meant |
| `knowledge rules packs [--json]` | every rule group built in: whether this vault has it, when it is offered, one line on what it holds; then the personal choices and their answers | before a new vault (it needs none), and when your work changes: to see what `rules add` can add |
| `knowledge rules add [<group>…] [--choices <question>=<answer>,…]` | puts a group's section and guards, or an answer, into Hard-Rules and the lock. It stamps only what it added, and changes nothing when it refuses: a name it does not know, a group or answer that is there already, a Hard-Rules that differs from the lock, a vault where no guard asks before this verb (it prints the line that adds one) | a group fits your work now: the text comes from the binary as it was reviewed, never retyped by an agent |
| `knowledge rules enable\|disable <group>` | turns a group's guards on or off. Its text stays in Hard-Rules and still loads | guards that do not fit this machine or project |
| `knowledge rules guard add --rule <id> --action deny\|ask --reason <text> …` | adds a guard to the lock: `--words "git push --force; git push -f"`, `--paths`, `--tools`, `--backstop` (staged names that fail a commit), each list comma-separated, and `--unless`, `--repo`, `--branch`, `--os` to narrow it. Add-only: no verb removes or weakens a guard, and the `rules-files` guard asks first | a rule the agent keeps breaking: a rule in a file is advice, a guard on every tool call is enforcement |

No verb takes a group out, as none removes a guard. By hand: delete its `##` section from
`00-Meta/Hard-Rules.md`, delete the guards whose `rule` was in that section from
`00-Meta/rules.lock`, then run `knowledge rules lock`. It names any guard you missed, and writes
nothing until none is left.

## Machine and session

| Verb | What it does | When, and why |
|---|---|---|
| `knowledge setup --plan \| --apply <id> \| --remove --plan` | this machine's setup across every harness found, planned before anything is written ([install.md](install.md), [remove.md](remove.md)). A new vault takes its rules from `--packs` and `--choices` | a new machine or harness, an update, a rules change: nothing is written before you read the plan |
| `knowledge update --plan [--release <file>]` | the latest release and this platform's steps; downloads nothing ([update.md](update.md)). `--release` reads GitHub's answer from a file, with no call: a draft or a test version | when you choose to check: nothing checks on its own |
| `knowledge config [<key>]` | the paths and settings the hooks see; a folder key prints the name in effect | a script needs the vault path, or a hook acts on the wrong folder |
| `knowledge hook session\|prompt\|pre-tool\|post-edit\|post-bash\|capture --harness <id> [--pin <v>]` | the hooks themselves: the harness's JSON on stdin, always exit 0; with `--pin`, a binary of another version stands down | not by hand: `setup` wires each harness to them. By hand only to debug, with a saved payload |
| `knowledge flush <session-id>` | a session's new turns into the daily log, once (a headless run of the harness's model) | the end-of-session hook runs it; by hand when the flush canary says a session never reached the log |
| `knowledge compile [--force] [--dry-run]` | a finished daily log into notes, once | the session hook runs it; by hand after a missed day |
| `knowledge records` | commits the records the hooks wrote, and pushes when every unpushed commit is a record | the hooks run it; by hand when the doctor's `auth` check names a failed run |
| `knowledge hubs` | regenerates the hub MOCs | a new note is not yet reachable from `00-MOC-Root`: a plan or daily note an agent's edit or a flush writes is linked at once, one written by hand is not; never edit a hub by hand |
| `knowledge usage [--month <YYYY-MM>] [--days N]` | the monthly token, model and cost digest | what a month cost, by project (`--projects`) or 5-hour window (`--blocks`); read locally, sent nowhere |
| `knowledge post-bash [--backfill <since>]` | one note per commit of the last 3 days that is newer than the vault's first; with `--backfill YYYY-MM-DD`, every one since that day, from before the vault too | you committed in a terminal with no agent, or a new vault should know what came before it |
| `knowledge --version` | the version, and whether SQLite's FTS5 is on | after an install or update, and in a bug report |
| `knowledge <verb> --help` | the verb's usage, when to use it and why; runs nothing | before running a verb you have not used, and instead of guessing its flags |
