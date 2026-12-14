# Knowledge vault

An Obsidian vault that is Claude Code's long-term memory. It holds who the owner is, their rules,
an index of their repositories, what they have learned, and machine-written records of sessions,
commits and decisions. Hooks from [knowledge](https://github.com/atlasatakahraman/knowledge)
feed it and read from it, so an agent can answer a question about the owner's work **without
reading files**. Why it is built this way: [Why-This-Exists](00-Meta/Why-This-Exists.md).

Start at [`00-Meta/00-MOC-Root.md`](00-Meta/00-MOC-Root.md). If an answer isn't reachable from
there in two hops, the vault has a gap.

## First steps

1. Fill [`00-Meta/Identity.md`](00-Meta/Identity.md) and [`00-Meta/Hard-Rules.md`](00-Meta/Hard-Rules.md).
   Every `FILL:` comment is a placeholder: `grep -rn "^<!-- FILL:" 00-Meta` lists what is left. Both load
   whole into every session, so this is the highest-value writing in the vault.
2. Add a page per repository with `/knowledge new repo`.
3. Replace the questions in [`00-Meta/retrieval-cases.json`](00-Meta/retrieval-cases.json) with
   ones this vault must always answer, each naming the note that answers it. the doctor's
   `retrieval` check runs them every day.
4. Choose a licence for the notes, if they will ever be shared, and add it as `LICENSE.md`.

Installing the engine itself (hooks, config, the binary) is the knowledge engine's
`docs/install.md`.

## Layout

| Path | Holds | Written by |
|---|---|---|
| [`00-Meta/`](00-Meta/) | Identity, Hard-Rules, Conventions, Retrieval-Protocol, Hook-Lifecycle, Why-This-Exists, Forward-Links, the root MOC, `retrieval-cases.json` | you; `knowledge compile` adds rules |
| [`10-Repos/`](10-Repos/) | **An index only:** one folder note per repository, with a `checkout:` pointer. A repo's own `docs/` is its wiki | you |
| [`20-Knowledge/`](20-Knowledge/) | What you have learned, one concept per note | you; `knowledge compile` |
| [`30-Sessions/`](30-Sessions/) | Daily logs, `YYYY/MM/YYYY-MM-DD.md`, split at the configured rollover hour | `knowledge flush`; `/knowledge-log` |
| [`40-Plans/`](40-Plans/) | Every plan, one folder each | you |
| [`50-Ops/`](50-Ops/) | `Commits/`, `Usage/`, `Health/`, `decisions.jsonl` (the decision ledger); `hook-events.jsonl` and `brain-compile-state.json` are gitignored | the hooks |
| [`60-Decisions/`](60-Decisions/) | ADRs: `Repos/<Remote-Name>/` per repo, `Identity/` for the vault, hooks and agent | you; `knowledge compile` |
| [`80-Assets/`](80-Assets/) | Attachments: pasted images, diagrams, brand masters | you |
| [`90-Inbox/`](90-Inbox/) | Unsorted capture, kept empty | you |
| `00-MOC-Sessions`, `00-MOC-Plans`, `00-MOC-Ops` | Generated hubs. Never edit by hand | `knowledge hubs` |

Every hook, its event and its cost: [Hook-Lifecycle](00-Meta/Hook-Lifecycle.md).

## Daily use

**What happens by itself:**

- Session start: the vault fast-forwards if it is clean, and any `!!` line is shown.
- Each prompt: the names of matching vault notes are injected.
- Edits: the note is reindexed at once, by the `knowledge` binary.
- Session end: once the last flush is written, the records (logs, commit notes, ledger) are
  committed and pushed, so another machine pulls them. The next session start retries any left behind.
- Commits in any repo under `devRoot`: one note each in `50-Ops/Commits/`.
- Every `AskUserQuestion` answer: appended to `50-Ops/decisions.jsonl` at the next flush.
- Writing a vault note: a missing `type`/`created` or a link to nothing is reported at once.
- Compaction, session end, and every 20 minutes of turns: the new part of the session is flushed
  into today's note.
- The first compaction or session end after a day's log is finished: that log is compiled into
  ADRs and knowledge.
- Once a day: the usage digest.

**What is yours:**

- **Commit with a body that says why.** The commit note copies the body verbatim.
- **Push.** The vault and the skeleton pull themselves at session start; neither pushes.
- **Review `90-Inbox/`** and file what's there.
- **Read the `!!` lines** at session start. See Troubleshooting.

## Commands

| Command | Does | Cost |
|---|---|---|
| `/knowledge new <kind>` · `/knowledge edit <kind>` | Create or edit a note. Kinds: `structure · repo · docs · command · commit · task · hook · plan · decision` | the session's tokens |
| `/knowledge new decision --ledger` | Walk the captured `AskUserQuestion` answers and promote each to an ADR or `not-a-decision` | the session's tokens |
| `/knowledge-interview` | A few questions about one subject (you, your rules, what the vault must answer), then one diff | the session's tokens |
| `/knowledge-log` | Write or append today's session note | the session's tokens |
| `/knowledge-usage` | This month's token/cost digest into `50-Ops/Usage/` | free |
| `/knowledge-commits` | Run the commit recorder over the whole month | free |
| `/knowledge-sync` | Re-index the vault and the repo docs, verify links | free |
| `knowledge doctor --pretty` | The health check | free |
| `knowledge doctor --repair --record --pretty` | The daily sweep: rebuild derived artifacts, check, record a line in `50-Ops/Health/` | free |
| `knowledge find <words>` | Search the vault: ranked notes, each with its best passage | free |
| `knowledge graph <note> [<note>]` | A note's links in and out, or the path between two notes | free |
| `knowledge find <symbol> --code` | Where a symbol in the checkouts' code is defined, with its signature | free |
| `knowledge graph <symbol> [<symbol>] --code` | What uses a symbol and what it uses, or the path between two | free |

## Troubleshooting

| You see | Means | Fix |
|---|---|---|
| `!! KNOWLEDGE FLUSH FAILING since …` (or `COMPILE`) | A background `claude -p` failed; the reason is in the line | Auth: run `claude`, then `/login`. The line clears on the next success |
| `!! FLUSH CANARY: …` | Sessions are captured but no daily note for 3+ days | Read the tail of `50-Ops/hook-events.jsonl`, then run `knowledge flush <session-id> --dry-run` |
| `!! VAULT HEALTH FAIL (date): failing: …` | The last daily sweep failed | `knowledge doctor --pretty` |
| `!! VAULT PULL skipped: …` | The vault has uncommitted changes, or cannot fast-forward | Commit or stash, then `git pull --ff-only` |
| `!! SKELETON PULL skipped: …` (or `failed`) | The skeleton checkout has uncommitted changes, or cannot fast-forward | Commit or stash there, then `git pull --ff-only` |
| `!! RECORDS committed but not pushed` | You have unpushed commits of your own; a push would send them too | Push when they are ready; the records go with them |
| `!! RECORDS not committed: gitleaks is not on PATH …` | Records are never committed unscanned | Install gitleaks (the skeleton's `docs/install.md` § Prerequisites), then restart Claude Code so the hooks see the new `PATH` |
| `!! KNOWLEDGE RECORDS FAILING since …` | The records commit or push failed: offline, a gitleaks finding, a rebase conflict | Follow the reason; `knowledge records` retries |
| `!! SKELETON x is behind the vault's pin y` | Another machine moved the vault to a newer skeleton; this one has not pulled it | `git -C <skeleton> pull --ff-only` |
| `!! SKELETON x is ahead of the vault's pin y` | The skeleton moved on; the vault is still written for the older one | Read the skeleton's changes since `y` (`git -C <skeleton> log vy..`), adapt the vault, then set `.skeleton.json` to `x` and commit it |
| `knowledge doctor` FAIL in `vault-index` | Notes the index hasn't caught up with, or rows for files that are gone, or a CRLF note | `knowledge doctor --repair`; convert the note to LF |
| `knowledge doctor` FAIL in `retrieval` | A question in `retrieval-cases.json` no longer returns its note | A renamed note, a CRLF note, or a search regression. `failed` lists each query and what it got |
| `knowledge doctor` FAIL in `frontmatter` | A note lacks `type:` or `created:` | Add them ([Conventions](00-Meta/Conventions.md)) |
| `knowledge doctor` FAIL in `links` | A `[[link]]` resolves to nothing | Fix it, or list it in `00-Meta/Forward-Links.md` |
| `knowledge doctor` FAIL in `reach` | A note more than 2 hops from the root MOC (a record, 3) | Link it from its folder's MOC |
| `knowledge doctor` FAIL in `commits` | A commit from the last 3 days has no note | `knowledge post-bash --backfill <date>` |
| `knowledge doctor` FAIL in `skeleton-version` | The skill or a command does not point into one knowledge checkout, or `.skeleton.json` pins another version | Run `knowledge setup --plan`, then `--apply` its id (or step 4 of the skeleton's `docs/install.md`); for the pin, the two `!! SKELETON` rows above |
| `find --code` misses a repo after a rename | The code map is kept per checkout folder | [Conventions](00-Meta/Conventions.md) § Renaming a repository |
