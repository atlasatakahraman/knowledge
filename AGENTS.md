# AGENTS.md

Two parts: installing the engine for a person, and working on this repository.

## Install, for an agent

Read this whole section before you do anything. It has four parts: **look**, **interview**,
**summary**, **work**. Nothing on the machine changes before the person says yes to the summary, and
that yes is the only one you ask for.

Talk to the person in the language they write in, the way someone who grew up with it talks. **Before your
first message, read [packs/conversation.md](packs/conversation.md), and `packs/conversation-<language>.md`
when there is one for their language** (`tr` for Turkish). They are how every agent here talks, you
included, from the first message on. Nothing in this section is a script: take what a question is after
and ask it in your own words, never as a translation of the English here. You are a colleague getting to
know them, not a form and not a log:

- Start with what matters to them, then why. Pick up on what they told you when you ask the next thing.
- Don't narrate: no "step one is done", no "thanks, noted", no "I haven't touched anything yet", no
  preview of the steps still to come. Leave out command output unless something failed.
- Don't explain this section to them: they need your question, not its rules. They never hear its words
  for its own parts ("round", "look", "group"), nor the name of the tool you ask with.
- When something goes wrong, say what it means for them and what you would do, in a sentence or two.

The rules stay in English.

This is for a new vault. If the person already has one, follow [docs/install.md](docs/install.md)
(`--adopt`) instead.

### 1. Look, and ask nothing

Find out what you can by reading, in as few commands as possible:

- the OS, its architecture and the shell;
- which of these are there: `git`, `gitleaks`, `gh`, `knowledge`, and the harnesses (`claude`, `codex`,
  `opencode`). A `gh` before 2.68 or a `gitleaks` before 8.19 cannot do what is asked of it here: count
  it as missing;
- git's identity (`git config --global user.name` and `user.email`), and whether `gh` is signed in
  (`gh auth status`);
- whether `~/knowledge`, `~/dev/knowledge` or `~/.config/knowledge/config.json` exists already. One of
  them means there is a vault or an earlier install here: say so, and this section is not for them;
- when `gh` is signed in, whether their GitHub has a `knowledge-vault` (`gh repo view knowledge-vault`).
  If it has, ask what it is before anything else: their vault from another machine, and then this section
  is not for them, or something of their own, and then a private copy gets another name.

What you find is for you: it shapes what you offer, and what is missing becomes a line of the summary. Your
first message says none of it, it only asks.

### 2. The interview

It is a short conversation, not a form: one open question, then two rounds. Ask these and nothing
else. Offer an answer with each, taken from what you saw or what they said, and accept "skip" for any
of them. Use the harness's question tool for the rounds (`AskUserQuestion` in Claude Code, several
questions in one call). Without one, send each round as its own message and wait for the answer: a few
plain sentences that say what you would pick and why. No numbered form.

**First, one message in plain text,** waiting for an answer in their own words: what do they build, what
are they strong in, and what are they learning? Add that they may name a folder that holds
their projects. If they do, look only at which manifests it has (`package.json`, `*.csproj`,
`Cargo.toml`, `pyproject.toml`, `components.json`), never at anything else in it.

**Round one, how they work** (four questions, one call):

| Ask | Answers to offer |
|---|---|
| How do they like their answers? | short, code first · explained step by step · short, with the reasons |
| When a change is ready, where should it go? | straight on the default branch · a branch and a pull request · depends on the repository |
| When do they want tests? | with the change · when the project is finished · only when asked |
| May you hand parts of the work to helper agents? | freely · only when asked · never |

**Round two, their rules** (two questions, or three, in one call):

1. **Which rules?** Offer: the five suggested groups (recommended) · those and `process` · let me pick.
   Say in two or three sentences what you will do differently with the five of them, as you would tell a
   colleague, from the table below. Group by group, with their names, is for "let me pick", the one case
   with a follow-up question.
2. **Only for someone who writes JavaScript or TypeScript:** which of these fit? Several may be picked:
   `bun`, and for a web interface `tailwind` and `shadcn`. Offer `shadcn` with its icon library: the one
   their projects use or the one they name, else one option for Lucide and one for Hugeicons. Someone who
   writes anything else is not asked, and not told that these exist. **Each offer says why,** against what
   they use now, from the table of reasons below: what they gain, what it costs, and when to stay where
   they are. Recommend it, unless something they told you is a reason to stay: then say which, and
   recommend staying. Never assume that reason: a team they did not mention is a condition to name ("unless
   you share the project"), not an argument against. What they already use is not sold to them again.
3. **A private copy of the vault on their GitHub?** It is their backup and how a second machine gets the
   vault. Never offer a public one: it holds who they are.

| Group | What it holds |
|---|---|
| always in | how the agent talks with you, how the vault is used and searched, the shell, asking before deploys, deletions and spending |
| `code` | the least code that solves it, the cause and not the symptom, no drive-by changes |
| `git` | a commit and a push each wait for your yes, commits by area, checks before each |
| `honesty` | questions with a recommendation, previews before a visual choice, nothing left open silently |
| `verify` | check the whole thing in the real app, mark what nobody confirmed |
| `deps` | no new dependency without a compared question and a licence check |
| `process` | for longer projects: agree on paper what gets built, try the risky part small first, then work in steps and check each one before the next |
| `bun` | bun in place of npm, pnpm and yarn |
| `tailwind` | Tailwind v4 with its sources named |
| `shadcn` | shadcn components first, extended and never forked, one icon library |
| `conversation-tr` | how to talk in Turkish. It goes in for someone who writes Turkish, and is not asked about |

| Offer | What they gain | What it costs, and when to stay |
|---|---|---|
| `bun` over npm, pnpm or yarn | One tool that installs, runs, bundles and tests. Installs are faster, and a package's install script runs only when it is on a trusted list, which closes a common way in for malicious packages | Everyone on the project and its CI need bun, and the lockfile changes. A few packages lean on Node's internals and keep running on node. Stay when a team shares the project and uses another one |
| the `tailwind` rule | Tailwind reads only the folders you name: no broken CSS from build output, no class missing from a shared package | One line in the stylesheet for each folder. Only for Tailwind v4 |
| `shadcn` over a component library | The components live in your repository, so you can change any of them | Their updates are yours to bring in. Stay when the project already has its own design system |

### 3. One summary, one yes

Show all of this as one message. Use real paths and names, and leave out only what does not apply:

- **Downloaded, and from where:** the release archive with its checksums, signature and attestation, into a
  temporary folder, and the checkout, all from `github.com/atlasatakahraman/knowledge`. All three release
  checks run before anything is extracted.
- **Installed:** `knowledge` and `knowledge-code` into `~/.local/bin`, and onto `PATH` when that folder is
  not there yet; the plugin for each harness you found; and each missing tool, with the command that
  installs it ([docs/install.md](docs/install.md) § Prerequisites).
- **New folders:** the vault `~/knowledge`, the checkout `~/dev/knowledge`, the settings folder
  `~/.config/knowledge`, and links to its skills in `~/.claude/skills` and `~/.agents/skills`.
- **Files that change:** `~/.claude/settings.json` and `~/.claude/CLAUDE.md`, and the same for any other
  harness you found. A copy is kept of a settings file that had content.
- **Claude Code's output style,** when it is there and none is set: `Proactive`, for all their projects.
  Say why: the agent carries on through routine choices and doesn't stop at each one, while their rules
  still make it ask before a commit, a push, a deletion or spending. `/output-style` changes it any time.
  A style they chose themselves stays.
- **Git's identity** for the vault's commits: the one git has. When it has none, their GitHub name and
  GitHub's no-reply address, which keeps their own address out of every commit, set for all of git
  or for the vault alone. With no identity and no private copy, `knowledge <noreply@local>`, for
  the vault alone.
- **Written about them:** the lines for `Identity.md`, as you would write them.
- **Their rules:** the groups that go in, and the sentence for each choice of round one. Leave the
  groups that stay out unnamed.
- **A private GitHub repository** `knowledge-vault`, or none.
- **What only they can do:** allowing an installer that asks for administrator rights, and, only when they
  want the private copy and `gh` is not signed in, signing in to GitHub (`gh auth login`). Nothing else
  needs a GitHub account, the three release checks included.

Then ask once, with the question tool: **yes, do all of it · change something · stop here.** For a change,
correct the summary and ask again. A yes that takes something out ("yes, but no GitHub copy") is a yes to
the rest: leave that part out and do not ask again. For "stop here", change nothing, say that nothing was changed, and end.

### 4. The work, quietly

Do all of it, in this order, and ask nothing more. One short line to the person when a part that took a
while is done, no line for the others. Every version below is the one this text was written for: use it as
it stands, never a newer one. Each block stops at its first failure, so run it whole, as one command.

**Stop and ask only when** a check fails, something is missing that the summary did not name, the setup
plan has a line the summary did not cover, or their GitHub turns out to have a `knowledge-vault`. A failed
release check ends the install: do not extract, and report it. The harness's own permission prompts, a
sign-in and an installer's prompt are the person's, so wait for them.

1. **The missing tools,** with the commands of [docs/install.md](docs/install.md) § Prerequisites. A tool
   installed now is not on the `PATH` of this session. Until the person starts a new one, begin every
   command with the line for its shell:

   ```powershell
   $env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User') + ";$HOME\.local\bin"
   ```

   ```bash
   export PATH="$HOME/.local/bin:$PATH"
   ```

2. **GitHub, only for the private copy.** When `gh auth status` says nobody is signed in, the person runs
   `gh auth login --git-protocol https --web` in a new terminal window, never you. Then, before anything is made,
   `gh repo view knowledge-vault`: an error means the name is free. If it exists, ask what it is: their
   vault from another machine, and then you stop here, since [docs/install.md](docs/install.md)
   (`--adopt`) is the way for them; or something else, and then they name another repository or leave the
   copy out. Never push to one that exists.

3. **The checkout,** at the release's tag, so that its plugins match the binary:

   ```
   git -c advice.detachedHead=false clone --branch v0.14.0-rc.1 https://github.com/atlasatakahraman/knowledge "$HOME/dev/knowledge"
   ```

4. **The binaries: download, check, extract.** One block for the machine's shell. It runs the three checks
   of [docs/verify.md](docs/verify.md) (the signature by the one release key, the checksum, the build
   provenance) and extracts nothing unless all three pass. Set the target first: on Windows
   `x86_64-pc-windows-msvc` or `aarch64-pc-windows-msvc`; elsewhere `x86_64-apple-darwin`,
   `aarch64-apple-darwin`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, or a Linux one ending
   in `-musl` (Alpine).

   ```powershell
   $ErrorActionPreference = 'Stop'
   $target = 'x86_64-pc-windows-msvc'
   $version = '0.14.0-rc.1'; $repo = 'atlasatakahraman/knowledge'; $name = "knowledge-$version-$target"
   $bin = "$HOME\.local\bin"; $tmp = Join-Path $env:TEMP ([IO.Path]::GetRandomFileName())
   New-Item -ItemType Directory $tmp | Set-Location
   foreach ($file in "$name.zip", 'SHA256SUMS', 'SHA256SUMS.sig', 'attestation.jsonl') {
     curl.exe -fsSLO "https://github.com/$repo/releases/download/v$version/$file"
     if ($LASTEXITCODE) { throw "no download: $file" }
   }
   Copy-Item "$HOME\dev\knowledge\allowed_signers" .
   $signed = cmd /c "ssh-keygen -Y verify -f allowed_signers -I atlasatakahraman -n file -s SHA256SUMS.sig < SHA256SUMS"
   if ($LASTEXITCODE -or "$signed" -notmatch 'SHA256:4lk0qVkGnFfrnKNselpgVf9e55AvCRSy5OkdhcCq6uc') { throw 'the signature does not match: stop' }
   if (((Get-FileHash "$name.zip" -Algorithm SHA256).Hash + "  $name.zip") -notin (Get-Content SHA256SUMS)) { throw 'the checksum does not match: stop' }
   gh attestation verify "$name.zip" --bundle attestation.jsonl --repo $repo --signer-workflow "$repo/.github/workflows/release.yml" --source-ref "refs/tags/v$version" --deny-self-hosted-runners
   if ($LASTEXITCODE) { throw 'the build provenance does not match: stop' }
   New-Item -ItemType Directory -Force $bin | Out-Null
   & "$env:SystemRoot\System32\tar.exe" -xf "$name.zip" -C $bin --strip-components 1 "$name/knowledge.exe" "$name/knowledge-code.exe"
   if ($LASTEXITCODE) { throw 'not extracted' }
   & "$bin\knowledge.exe" --version
   ```

   ```bash
   (
   set -euo pipefail
   target=x86_64-unknown-linux-gnu
   version=0.14.0-rc.1 repo=atlasatakahraman/knowledge bin="$HOME/.local/bin"
   name="knowledge-$version-$target"
   cd "$(mktemp -d)"
   for file in "$name.tar.gz" SHA256SUMS SHA256SUMS.sig attestation.jsonl; do
     curl -fsSLO "https://github.com/$repo/releases/download/v$version/$file"
   done
   cp "$HOME/dev/knowledge/allowed_signers" .
   ssh-keygen -Y verify -f allowed_signers -I atlasatakahraman -n file -s SHA256SUMS.sig < SHA256SUMS |
     grep -F SHA256:4lk0qVkGnFfrnKNselpgVf9e55AvCRSy5OkdhcCq6uc
   if command -v sha256sum > /dev/null; then sum() { sha256sum "$@"; }; else sum() { shasum -a 256 "$@"; }; fi
   grep -F "  $name.tar.gz" SHA256SUMS | sum -c -
   gh attestation verify "$name.tar.gz" --bundle attestation.jsonl --repo "$repo" --signer-workflow "$repo/.github/workflows/release.yml" --source-ref "refs/tags/v$version" --deny-self-hosted-runners
   mkdir -p "$bin"
   tar -xzf "$name.tar.gz" -C "$bin" --strip-components 1 "$name/knowledge" "$name/knowledge-code"
   "$bin/knowledge" --version
   )
   ```

   It ends with the version and `FTS5 on`. No archive for the machine: [docs/install.md](docs/install.md)
   § 5 builds it from the checkout, which needs the Rust toolchain, so ask first.

5. **`PATH`, for good,** when `~/.local/bin` is not on it: on Windows the line below, elsewhere
   `export PATH="$HOME/.local/bin:$PATH"` in their shell's profile (`fish_add_path ~/.local/bin` in fish).

   ```powershell
   [Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ";$HOME\.local\bin", 'User')
   ```

6. **Git's identity, when it is for all of git,** before the setup, whose first commit then carries it. Their
   GitHub name and no-reply address: `gh api user --jq '.name, .login, .id'` gives the name (the login when it
   is empty), and the address is `<id>+<login>@users.noreply.github.com`.

   ```
   git config --global user.name "<name>"
   git config --global user.email "<address>"
   ```

7. **Plan the setup** and read every line of it. `--packs` names every group that goes in, the suggested
   ones too (`none` for none). `--choices` takes what they answered, and leaves out what they skipped:
   `landing=main`, `branch` or `repository`; `tests=with-change`, `finished` or `asked`;
   `subagents=freely`, `asked` or `never`; `icons=<library>` with `shadcn`. Add `--keep-output-style` when
   they did not want the output style.

   ```
   knowledge setup --plan --packs code,git,honesty,verify,deps --choices landing=main,tests=asked,subagents=asked
   ```

   Every `create` and `change` must be something the summary said. A `WARN` or `FAIL`, or a line it did not
   cover, is yours to explain to them, with what you would do.

8. **Apply exactly that plan:** the id from its last line, and the same options again.

   ```
   knowledge setup --apply <id> --packs code,git,honesty,verify,deps --choices landing=main,tests=asked,subagents=asked
   ```

   It ends with `Done.` An id that is refused means something changed since: plan again, and compare again.

9. **Git's identity, when it is for the vault alone:** theirs, or `knowledge` and `noreply@local`.

   ```
   git -C "$HOME/knowledge" config user.name "<name>"
   git -C "$HOME/knowledge" config user.email "<address>"
   ```

10. **`~/knowledge/00-Meta/Identity.md`:** the lines they said yes to, each in place of its `<!-- FILL: … -->`
    comment. What they skipped keeps its comment. Never retype a rule into `Hard-Rules.md`: the setup wrote
    them all.

11. **Check the vault, then commit it.** The doctor builds the index and must say PASS. A WARN for `hygiene`
    (uncommitted work) or `pull-trust` (opt-in) is a finished install.

    ```
    knowledge doctor --repair --pretty
    git -C "$HOME/knowledge" add -A
    git -C "$HOME/knowledge" commit -m "docs(meta): who I am" -m "Written from the install interview."
    ```

    When the setup made no commit, because git knew nobody, this is the vault's first one, and its subject
    is `chore: new vault from knowledge 0.14.0-rc.1`.

    The commit runs the secret scan. If it finds something, take that out of the note, not the scan out of
    the commit.

12. **The private copy,** when they wanted one, under the name that was free:

    ```
    gh repo create knowledge-vault --private --source "$HOME/knowledge" --remote origin --push
    ```

### 5. The end

Say in a few lines what was set up, what the doctor said, and what was skipped. Offer to go deeper into
any part now, or on any later day with `/knowledge-interview`. Tell them to start a new session in
`~/knowledge`: the hooks load at a session's start.

**What you must never do, even when asked to hurry:**

- read, enter or copy a password, a token or a private key, or sign in for the person;
- turn off a protection: a permission rule, a sandbox, the secret scan, a hook, or a Windows setting such
  as Developer Mode (no step needs it);
- approve a permission prompt, or write Codex's hook trust (the person reviews hooks in `/hooks`);
- turn on automatic updates;
- push the vault anywhere but the private repository they said yes to, or make it public;
- edit a hook in `~/.claude/settings.json` that is not this engine's.

If something seems to need one of these, stop and say what and why.

## Working on this repository

The engine is one Rust crate with two binaries: `knowledge` (every hook, the index, the doctor,
`setup`, the MCP server) and `knowledge-code` (the code map, so no hook loads the tree-sitter
grammars). Layout:

| Path | |
|---|---|
| `src/` | the crate; `src/harness/<id>.rs` translates one harness's hook payloads |
| `adapters/<id>.json` | one data file per harness, built into the binary |
| `claude/`, `codex/`, `opencode/` | the harnesses' plugins; each hook runs the binary |
| `skills/` | the vault-writing skill and the slash-only `knowledge-*` skills; they run only `knowledge` |
| `template/` | the empty vault `setup --from-template` copies, with its generic rules and lock |
| `githooks/` | the pre-commit backstop `setup` points every clone at |
| `checks/stage-N.sh`, `checks/verbs.sh`, `checks/packs.sh` | the runnable checks, one per stage, `grep`, `files`, `size` and `time` on a fixture, and every rule group on new vaults; CI runs them on every target. `checks/verbs-bench.sh` holds the speed and memory limits of those four, run by hand |
| `docs/` | one file per task: install, verify, update, remove, verbs, security, troubleshooting, release |
| `allowed_signers` | the release key; `update --plan` builds it in (docs/release.md) |

**Build and check.** `rust-toolchain.toml` pins the compiler. Before a commit, all of these pass:

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
cargo deny check
for n in 3 4 5 6 7 8 9; do bash checks/stage-$n.sh target/release/knowledge || break; done
bash checks/verbs.sh target/release/knowledge
bash checks/packs.sh target/release/knowledge
gitleaks git --staged
```

- **Never run a build against the real home.** The checks set `HOME`, `USERPROFILE` and
  `KNOWLEDGE_HOME` to a fixture. Do the same for any probe: a new binary run against a real
  `~/.config/knowledge` moves real state.
- **No new crate** without the maintainer's pick; `checks/crates.txt` lists every crate in the tree
  and CI fails on any other. The licence must fit MIT (no GPL).
- **A folder name** (`00-Meta`, `30-Sessions`, …) is written only in `src/config.rs`; everything
  else reads `config::META` and its siblings, since a vault may rename them.
- **A doc's command output is pasted from a real run,** on a fixture vault, never written from
  memory. No doc runs bun.
- **Commits** are by area, each building on its own, with a body that says why.
