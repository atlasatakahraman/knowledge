#!/usr/bin/env bash
# Stage 9's runnable check (S9.3, layout and conventions as config): a vault with two folders
# renamed through config.json passes the doctor's vault checks; a bad `folders` is refused; a vault
# made by `setup --from-template` passes them with the generic packs locked; no folder name is
# written in src/ outside config.rs. S9.4: the docs exist, one per task. S9.5 (signed releases):
# allowed_signers holds one file-only ed25519 key, docs/verify.md names its fingerprint, and a
# fixture key's signature and checksum pass and fail as docs/verify.md says. S9.7: the session-start
# pull runs past uncommitted changes and stops, merging nothing, only at one origin also changed. Every run is on a
# fixture HOME and KNOWLEDGE_HOME, so the real state never moves. Builds nothing. Run from the repo
# root:
#   bash checks/stage-9.sh target/release/knowledge
set -u
BIN=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
ROOT=$(cd "$(dirname "$0")/.." && pwd)
fails=0
pass() { echo "PASS  $1"; }
fail() { echo "FAIL  $1"; fails=$((fails + 1)); }
check() { if eval "$2"; then pass "$1"; else fail "$1"; fi; }
native() { if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi; }

TMP=$(mktemp -d)
export HOME="$TMP/user" USERPROFILE="$TMP/user" KNOWLEDGE_BIN="$BIN" TMPDIR="$TMP" TMP TEMP="$TMP" # failures land in temp
unset KNOWLEDGE_CONFIG XDG_CONFIG_HOME CLAUDE_CONFIG_DIR CLAUDE_INVOKED_BY
LIMIT="timeout 120"; command -v timeout > /dev/null || LIMIT="" # macOS has none
k() { $LIMIT "$BIN" "$@"; }
# The doctor's checks that read the vault, not this machine's transcripts or harnesses.
VAULT_CHECKS=vault-index,retrieval,frontmatter,links,pointers,reach,commits,priming,priming-size,rules,portable
doctor_ok() { k doctor --json --only "$VAULT_CHECKS" > "$TMP/doctor.json" 2>&1; }

# --- A vault with `meta` and `sessions` renamed --------------------------------------------------
export KNOWLEDGE_HOME="$TMP/home"
mkdir -p "$KNOWLEDGE_HOME" "$HOME/.claude" "$TMP/dev"
V="$TMP/renamed"
cp -R "$ROOT/template" "$V"
mv "$V/00-Meta" "$V/Meta"
mv "$V/30-Sessions" "$V/Journal"
git -C "$V" init -q
VN=$(native "$V")
conf() { printf '{"vault": "%s", "devRoot": "%s"%s}\n' "$VN" "$(native "$TMP/dev")" "$1" > "$KNOWLEDGE_HOME/config.json"; }
conf ', "folders": {"meta": "Meta", "sessions": "Journal"}'
printf '# Mine\n\n@%s/Meta/Identity.md\n@%s/Meta/Hard-Rules.md\n' "$VN" "$VN" > "$HOME/.claude/CLAUDE.md"

check "config prints the renamed folders, and the default for one not named" \
  '[ "$(k config meta)" = Meta ] && [ "$(k config sessions)" = Journal ] && [ "$(k config ops)" = 50-Ops ]'
k doctor --repair --pretty > /dev/null 2>&1
check "the renamed vault passes the doctor's vault checks" 'doctor_ok'
doctor_ok || sed 's/^/      /' "$TMP/doctor.json" | head -20
check "rules reads the lock from the renamed meta folder" \
  'k doctor --json --only rules | grep -q "match Meta/rules.lock"'
day=$(k doctor --json --only sessions | sed -n 's/.*"day":"\([0-9-]*\)".*/\1/p')
check "sessions finds no note for the day before one is written" \
  '[ -n "$day" ] && k doctor --json --only sessions | grep -q "\"note\":false"'
mkdir -p "$V/Journal/${day:0:4}/${day:5:2}"
printf -- '---\ntype: session\ncreated: %s\n---\n\n# %s\n' "$day" "$day" > "$V/Journal/${day:0:4}/${day:5:2}/$day.md"
check "sessions finds the day's note in the renamed sessions folder" \
  'k doctor --json --only sessions | grep -q "\"note\":true"'

for bad in '{"meta": "../Meta"}' '{"meta": "C:/Meta"}' '{"meta": "a\\\\b"}' '{"notes": "Notes"}' \
  '{"meta": "Meta", "sessions": "meta"}' '{"meta": ""}' '{"meta": "Meta/./x"}'; do
  conf ", \"folders\": $bad"
  check "a bad folders is refused: $bad" '! k rules list > "$TMP/bad.txt" 2>&1 && grep -q "\"folders" "$TMP/bad.txt"'
done
conf ', "folders": {"meta": "Meta", "sessions": "Journal"}'
check "the good folders are taken again" 'k rules list > /dev/null 2>&1'
unset KNOWLEDGE_HOME

# --- A vault from `setup --from-template` --------------------------------------------------------
# The skeleton as this working tree has it, and the plugin recorded as installed at its version,
# so setup never runs the real `claude plugin` (as in stage-6.sh).
export HOME="$TMP/fresh" USERPROFILE="$TMP/fresh"
SK="$TMP/sk"
mkdir -p "$SK" "$HOME/.claude/plugins"
for d in skills githooks template claude; do cp -R "$ROOT/$d" "$SK/$d"; done
cp "$ROOT/Cargo.toml" "$SK/"
git -C "$SK" init -q
ver=$(sed -n 's/^ *"version": "\(.*\)",$/\1/p' "$ROOT/claude/.claude-plugin/plugin.json")
printf '{"knowledge": {"source": {"source": "git", "url": "fixture"}}}\n' > "$HOME/.claude/plugins/known_marketplaces.json"
printf '{"version": 2, "plugins": {"knowledge@knowledge": [{"scope": "user", "version": "%s"}]}}\n' "$ver" > "$HOME/.claude/plugins/installed_plugins.json"
T="$TMP/tvault"
s() { k setup "$@" --vault "$(native "$T")" --dev "$(native "$TMP/tdev")" --skeleton "$(native "$SK")" --from-template; }
id=$(s --plan | tail -n 1 | sed -n 's/^plan \([0-9a-f]\{16\}\)$/\1/p')
s --apply "$id" > "$TMP/apply.txt" 2>&1
check "setup --from-template applies" '[ -n "$id" ] && [ -f "$T/00-Meta/rules.lock" ]'
k doctor --repair --pretty > /dev/null 2>&1
check "the template vault passes the doctor's vault checks" 'doctor_ok'
doctor_ok || sed 's/^/      /' "$TMP/doctor.json" | head -20
packs=$(k rules list --json | tr -d ' \n')
on() { printf '%s' "$packs" | grep -q "\"id\":\"$1\",\"section\":\"[^\"]*\",\"enabled\":true"; }
check "the generic packs are locked and enabled" \
  'on conversation && on tooling && on code && on git && on honesty && on verify && on safety && on knowledge && on deps'
check "no owner-specific pack ships" \
  '! printf "%s" "$packs" | grep -qE "\"id\":\"(purchases|people|repos|tauri|turborepo|bun|shadcn|design)\""'
check "the generic guards ship, and none bound to one machine or repo" \
  'k rules list | grep -q "^5 guards: rules-files, production, discard-work, push, dependency-add$"'
# S9.4 defects: a hooksPath spelled otherwise for our own folder read as the checkout's own, and a
# machine with no Claude Code session yet failed the doctor's budget check.
git -C "$T" config core.hooksPath "$(native "$SK")/githooks/."
check "a hooksPath naming our githooks in another spelling reads ok" \
  's --plan | grep -E "^  [a-z]+ +hooksPath +$(native "$T")" | grep -q "^  ok "'
check "no Claude Code session yet: the budget check passes with nothing to measure" \
  'k doctor --json --only budget | grep -q "\"ok\":true.*\"transcript\":null"'

# --- The health record names what failed, and a fixed failure stops alarming (2026-12-12) ---------
edited() { printf '{"tool_name":"Write","tool_input":{"file_path":"%s"}}' "$(native "$T/$1")" | k hook post-edit --harness claude; }
note() { mkdir -p "$(dirname "$T/$1")"; printf -- '---\ntype: plan\ncreated: 2026-12-12\n---\n\n# Note\n' > "$T/$1"; }
reached() { k doctor --json --only reach | grep -q '"ok":true'; }
for n in 40-Plans/2026-12-12-x/2026-12-12-x.md 40-Plans/2026-12-12-x/stages/x-stage-1.md 30-Sessions/2026/12/2026-12-12.md; do
  note "$n"
  check "a new note is linked from its hub when it is written: $n" '! reached && edited "$n" > /dev/null 2>&1 && reached'
done
note 90-Inbox/loose-note.md
k doctor --record > /dev/null 2>&1
health=$(ls "$T"/50-Ops/Health/health-*.md)
check "the health record names the note that failed" 'grep -qE "FAIL.*reach \(90-Inbox.loose-note\.md\)" "$health"'
k doctor --record > /dev/null 2>&1
check "the same failure swept again leaves one line" '[ "$(grep -c loose-note "$health")" = 1 ]'
export KNOWLEDGE_HOME="$TMP/sweephome"
mkdir -p "$KNOWLEDGE_HOME/state"
printf '{"vault": "%s", "devRoot": "%s"}\n' "$(native "$T")" "$(native "$TMP/nodev")" > "$KNOWLEDGE_HOME/config.json"
mark="$KNOWLEDGE_HOME/state/health-sweep.day"
printf '%s' "$(sed -n 's/^- \([0-9-]*\) .*/\1/p' "$health" | tail -n 1)" > "$mark"
rm "$T/90-Inbox/loose-note.md"
out=$(k hook session --harness claude < /dev/null 2>&1)
check "the alarm names the note, when it was swept, and that it may be fixed" \
  'printf "%s" "$out" | grep -qE "VAULT HEALTH FAIL \(swept [0-9-]+ [0-9:]+\): failing: .*loose-note.*may be fixed since"'
sleep 3
check "a failed day is not swept again within ten minutes" '! grep -q "replaced:" "$health"'
touch -d "20 minutes ago" "$mark" 2>/dev/null || touch -t "$(date -v-20M +%Y%m%d%H%M)" "$mark"
k hook session --harness claude < /dev/null > /dev/null 2>&1
for _ in $(seq 60); do grep -q "replaced:" "$health" && break; sleep 1; done
check "after that the session start sweeps again, and the fixed failure is gone" \
  'grep -q "replaced:.*loose-note" "$health" && ! grep -E "^- .*loose-note" "$health"'
# Which side moves, when the vault's pin is not the engine's version. A test version comes before its
# release, so an engine at 0.14.0 over a vault from 0.14.0-rc.1 is ahead of it, never behind.
pinned() { # <pin>: the line session start prints for it
  cp "$T/.skeleton.json" "$TMP/pin.json"; printf '{"version":"%s"}\n' "$1" > "$T/.skeleton.json"
  k hook session --harness claude < /dev/null 2>/dev/null | grep -o "SKELETON .* the vault's pin [^:]*"
  cp "$TMP/pin.json" "$T/.skeleton.json"
}
check "session start says nothing of the engine's own version, and which side moves for any other" \
  '[ -z "$(pinned "$ver")" ] && [ "$(pinned "${ver%%-*}-rc.0")" = "SKELETON $ver is ahead of the vault'"'"'s pin ${ver%%-*}-rc.0" ] && [ "$(pinned 99.0.0-rc.1)" = "SKELETON $ver is behind the vault'"'"'s pin 99.0.0-rc.1" ]'
unset KNOWLEDGE_HOME

# --- No folder name in src/ outside config.rs (comment lines left out) ---------------------------
hits=$(grep -nE '"[^"]*(00-Meta|10-Repos|20-Knowledge|30-Sessions|40-Plans|50-Ops|60-Decisions|80-Assets|90-Inbox)' "$ROOT"/src/*.rs |
  grep -v '/src/config\.rs:' | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//')
check "src/ names no folder outside config.rs" '[ -z "$hits" ]'
[ -z "$hits" ] || printf '%s\n' "$hits" | sed 's/^/      /'

# --- S9.4: the docs split by task, and `update --plan` -------------------------------------------
DOCS="$ROOT/README.md $(ls "$ROOT"/i18n/README.*.md) $ROOT/AGENTS.md $ROOT/.github/SECURITY.md $ROOT/.github/CONTRIBUTING.md $(ls "$ROOT"/docs/*.md)"
dead=""
for f in $DOCS; do
  dir=$(dirname "$f")
  for t in $(grep -oE '\]\([^)#[:space:]]+(#[^)]*)?\)' "$f" | sed -E 's/^\]\(//; s/\)$//; s/#.*//' | grep -vE '^[a-z]+:'); do
    [ -e "$dir/$t" ] || dead="$dead ${f#"$ROOT"/} -> $t"
  done
done
check "every link between the docs resolves" '[ -z "$dead" ]'
[ -z "$dead" ] || printf '      %s\n' $dead
check "the docs are one per task" \
  'for d in install verify update remove verbs security troubleshooting release; do [ -f "$ROOT/docs/$d.md" ] || exit 1; done'
# architecture.md and benchmark.md are contributor docs: the benchmark and the image build run through
# bun, so they name it. The rule is for the docs a user installs from. `bun` alone is the rule group
# AGENTS.md offers: a command is bunx, or bun with a subcommand, an option or a script after it.
BUN_DOCS=""
for f in $DOCS; do case "$f" in */docs/architecture.md|*/docs/benchmark.md) ;; *) BUN_DOCS="$BUN_DOCS $f" ;; esac; done
bun_commands() {
  grep -rnE '(^|[^[:alnum:]_./-])(bunx|bun +(-[[:alnum:]-]+|install|i|add|remove|update|run|x|test|build|create|init|link|pm|publish|upgrade|[[:alnum:]_./-]+\.[cm]?[jt]sx?))( |`|$)' "$@" 2>/dev/null
}
bun=$(bun_commands $BUN_DOCS "$ROOT/skills" "$ROOT/template")
check "no user doc, skill or template note names a bun command" '[ -z "$bun" ]'
[ -z "$bun" ] || printf '%s\n' "$bun" | sed 's/^/      /'
printf '%s\n' 'run `bunx --bun x`' 'bun install' '    bun --bun next' 'then bun assets/build.ts' '`bun run dev`' > "$TMP/bun.md"
check "and the search finds each kind of one" '[ "$(bun_commands "$TMP/bun.md" | wc -l)" -eq 5 ]'
# Each translated README mirrors README.md: its code blocks verbatim, and the same link and image
# targets once its own -<lang>- image names are read as README.md's. The language row, the
# "translation of README.md" line and in-page anchors (#ajanlar, #agents) differ by design.
# The translations live in i18n/, so their ../ prefix is dropped before the compare.
# One block differs by design too: the text to paste, the block that names the repository and
# AGENTS.md, is written in each README's own language. `fences FILE PASTE` prints every other
# block, writes that one to PASTE and how many there were to PASTE.n.
fences() {
  : > "$2"
  awk -v paste="$2" '
    /^```/ && !f { b = $0 "\n"; f = 1; next }
    /^```/ { b = b $0 "\n"; f = 0
             if (b ~ /github\.com\/atlasatakahraman\/knowledge/ && b ~ /AGENTS\.md/) { printf "%s", b > paste; n++ }
             else printf "%s", b
             next }
    f { b = b $0 "\n" }
    END { print n + 0 > (paste ".n") }' "$1"
}
targets() {
  grep -oE '\]\([^)]*\)|(src|srcset|href)="[^"]*"' "$1" | sed -E 's/^\]\(//; s/\)$//; s/^[a-z]+="//; s/"$//; s#^\.\./##' |
    sed -E 's/-(tr|es|pt|fr|de)(-phone)?-(light|dark)\.svg$/\2-\3.svg/' | grep -vE '^((i18n/)?README(\.[a-z]+)?\.md|#)' | sort
}
fences "$ROOT/README.md" "$TMP/paste.en" > "$TMP/en.fences"; targets "$ROOT/README.md" > "$TMP/en.targets"
tr_bad=""
for lang in tr es pt fr de; do
  r="$ROOT/i18n/README.$lang.md"
  [ -f "$r" ] || { tr_bad="$tr_bad missing:$lang"; continue; }
  fences "$r" "$TMP/paste.$lang" > "$TMP/$lang.fences"
  cmp -s "$TMP/$lang.fences" "$TMP/en.fences" || tr_bad="$tr_bad fences:$lang"
  targets "$r" | cmp -s - "$TMP/en.targets" || tr_bad="$tr_bad targets:$lang"
  # Its own images exist (the raw badges/ URLs are built by badges.yml, not kept here).
  for a in $(grep -oE '(src|srcset)="\.\./assets/[^"]*"' "$r" | sed -E 's/^[a-z]+="\.\.\///; s/"$//'); do
    [ -f "$ROOT/$a" ] || tr_bad="$tr_bad image:$lang:$a"
  done
done
check "each translated README keeps README.md's code blocks, links and images" '[ -z "$tr_bad" ]'
[ -z "$tr_bad" ] || printf '      %s\n' $tr_bad
paste_bad=""
for lang in en tr es pt fr de; do
  [ "$(cat "$TMP/paste.$lang.n" 2> /dev/null)" = 1 ] || paste_bad="$paste_bad $lang:$(cat "$TMP/paste.$lang.n" 2> /dev/null)"
done
same=$(for lang in en tr es pt fr de; do cksum < "$TMP/paste.$lang" 2> /dev/null; done | sort | uniq -d)
[ -z "$same" ] || paste_bad="$paste_bad same-text"
check "each README has one text to paste, its own: no two the same" '[ -z "$paste_bad" ]'
[ -z "$paste_bad" ] || printf '      %s\n' $paste_bad

# Every link to a heading lands, in the README's own page or in a doc it links to. The anchor is
# GitHub's: the heading's text lower-cased, everything but letters, marks, digits, `_`, `-` and
# spaces dropped, spaces made `-`, a repeat suffixed -1, -2. Python does it because awk on macOS
# and Ubuntu (mawk) cannot lower-case À or Ü.
PY=""; for p in python3 python; do command -v "$p" > /dev/null 2>&1 && "$p" -c 1 2> /dev/null && { PY=$p; break; }; done
if [ -z "$PY" ]; then
  echo "SKIP  every link to a heading lands: no python"
else
  anchors_dead=$("$PY" -I - "$ROOT/README.md" "$ROOT"/i18n/README.*.md << 'PYEOF'
import os, re, sys, urllib.parse
sys.stdout.reconfigure(encoding='utf-8')
def slugs(path):
    out, seen, fence = set(), {}, False
    for line in open(path, encoding='utf-8'):
        if line.startswith('```'):
            fence = not fence
            continue
        m = None if fence else re.match(r'#{1,6} +(.*?)\s*$', line)
        if not m:
            continue
        s = re.sub(r'\[([^\]]*)\]\([^)]*\)', r'\1', m.group(1)).lower()
        s = re.sub(r'[^\ẁ-ͯ\- ]', '', s).replace(' ', '-')
        n = seen.get(s, 0); seen[s] = n + 1
        out.add(s if n == 0 else f'{s}-{n}')
    return out
for f in sys.argv[1:]:
    text = open(f, encoding='utf-8').read()
    for t in re.findall(r'\]\(([^)\s]*#[^)\s]*)\)|href="([^"]*#[^"]*)"', text):
        t = t[0] or t[1]
        page, _, frag = t.partition('#')
        if re.match(r'[a-z]+:', page):
            continue
        target = os.path.normpath(os.path.join(os.path.dirname(f), page)) if page else f
        if not os.path.isfile(target) or urllib.parse.unquote(frag) not in slugs(target):
            print(f"{os.path.relpath(f, os.path.dirname(sys.argv[1])).replace(os.sep, '/')}->{t}")
PYEOF
)
  check "every link to a heading lands" '[ -z "$anchors_dead" ]'
  [ -z "$anchors_dead" ] || printf '      %s\n' $anchors_dead
fi

# The numbers the buttons and the hero show are the ones docs/benchmark.md measured: the tokens
# saved, the notes found, find's time rounded as its button rounds it, the guard, and the slowest
# of the prompt hook's three prompts. A label is read with any decimal comma as a point and "82 %"
# or "%82" as "82%". The hero draws its text as outlines, so its numbers are read in build.ts.
B="$ROOT/docs/benchmark.md"
tok=$(sed -n 's/.*\*\*\([0-9]*\)% fewer tokens overall\*\*.*/\1/p' "$B")
found=$(sed -n 's/^| Notes, [0-9]* questions | \([0-9]*\/[0-9]*\) |.*/\1/p' "$B")
find_ms=$(sed -n 's/.*`knowledge find` took ~\([0-9.]*\) ms.*/\1/p' "$B" | awk '{ printf "%.0f", $1 }')
hook=$(sed -n 's/^| Prompt hook [^|]*| \([0-9.]*\) \/ \([0-9.]*\) \/ \([0-9.]*\) ms.*/\1 \2 \3/p' "$B" | tr ' ' '\n' | sort -n | tail -1)
guard=$(sed -n 's/^| Guard [^|]*| \([0-9.]*\) ms |.*/\1/p' "$B")
plain() { sed -E 's/([0-9]),([0-9])/\1.\2/g; s/([0-9]) %/\1%/g; s/%([0-9]+)/\1%/g'; }
says() { grep -qF -- "$2" <<< "$1"; }
num_bad=""
[ -n "$tok" ] && [ -n "$found" ] && [ -n "$find_ms" ] && [ -n "$hook" ] && [ -n "$guard" ] ||
  num_bad="benchmark.md:tok=$tok,found=$found,find=$find_ms,hook=$hook,guard=$guard"
for kind in prompt-hook guard tokens find; do
  case $kind in
    prompt-hook) want=("~$hook ms") ;; guard) want=("~$guard ms") ;; tokens) want=("$tok%") ;;
    find) want=("$found" "~$find_ms ms") ;;
  esac
  labels=""
  for svg in "$ROOT"/assets/badges/$kind-*.svg; do
    labels="$labels$(sed -n 's/.*<title>\([^<]*\)<\/title>.*/\1/p' "$svg" | plain)|${svg#"$ROOT"/}"$'\n'
  done
  for r in "$ROOT/README.md" "$ROOT"/i18n/README.*.md; do
    labels="$labels$(grep "badges/$kind-" "$r" | sed -n 's/.*alt="\([^"]*\)".*/\1/p' | plain)|${r#"$ROOT"/}"$'\n'
  done
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    for w in "${want[@]}"; do says "${line%|*}" "$w" || num_bad="$num_bad ${line##*|}:$kind"; done
  done <<< "$labels"
done
# Every README's decimal timings, and build.ts's, are the two hooks'; build.ts's whole one is find's.
for f in "$ROOT/README.md" "$ROOT"/i18n/README.*.md "$ROOT/assets/build.ts"; do
  for t in $(plain < "$f" | grep -oE '~[0-9]+\.[0-9]+ ms' | tr -d ' ~' | sort -u); do
    [ "$t" = "${hook}ms" ] || [ "$t" = "${guard}ms" ] || num_bad="$num_bad ${f#"$ROOT"/}:~$t"
  done
done
bt=$(cat "$ROOT/assets/build.ts")
says "$bt" "\"$found\"" && says "$bt" "\"~$find_ms ms\"" || num_bad="$num_bad assets/build.ts:find"
while IFS= read -r lower; do
  says "$lower" "$tok%" || num_bad="$num_bad assets/i18n.mjs:$lower"
done < <(sed -n 's/.*lower: "\([^"]*\)".*/\1/p' "$ROOT/assets/i18n.mjs" | plain)
check "the buttons, the hero and every README show docs/benchmark.md's numbers" '[ -z "$num_bad" ]'
[ -z "$num_bad" ] || printf '      %s\n' $num_bad
old=$(grep -rln 'INSTALL\.md' $DOCS "$ROOT/src" "$ROOT/template" "$ROOT/skills" 2>/dev/null)
check "nothing points at INSTALL.md" '[ -z "$old" ]'
export KNOWLEDGE_HOME="$TMP/uhome"; mkdir -p "$KNOWLEDGE_HOME"
up=$(k update --plan 2>&1); ucode=$?
if [ $ucode -ne 0 ] && printf '%s' "$up" | grep -q "api.github.com"; then
  echo "SKIP  update --plan: GitHub's API is out of reach ($up)"
else
  check "update --plan names this binary, then says no release exists or names the latest" \
    'printf "%s" "$up" | head -n 1 | grep -q "^knowledge [^ ,]*, " && printf "%s" "$up" | grep -qE "^(No release is published yet at |latest release: v)"'
fi
# The same steps from a saved answer: with the release's attestation file the provenance check needs
# no sign-in, and a release from before it (0.13.2) keeps the command that asks GitHub.
printf '{"tag_name": "v9.9.9", "assets": []}\n' > "$TMP/empty.json"
target=$(k update --plan --release "$TMP/empty.json" | sed -n '1s/^knowledge [^ ,]*, //p' | tr -d '\r')
answer() { # <tag> <extra asset>...
  printf '{"tag_name": "%s", "html_url": "https://example.invalid/%s", "assets": [' "$1" "$1"
  sep=""; for a in "knowledge-${1#v}-$target.zip" SHA256SUMS SHA256SUMS.sig "${@:2}"; do
    printf '%s{"name": "%s", "browser_download_url": "https://example.invalid/%s"}' "$sep" "$a" "$a"; sep=", "
  done
  printf ']}\n'
}
answer v9.9.9-rc.1 attestation.jsonl > "$TMP/with.json"; answer v9.9.9 > "$TMP/without.json"
check "update --plan checks the provenance with the release's attestation file" \
  'k update --plan --release "$TMP/with.json" > "$TMP/with.txt" && grep -q "^   https://example.invalid/attestation.jsonl$" "$TMP/with.txt" && grep -qF "knowledge-9.9.9-rc.1-$target.zip --bundle attestation.jsonl --repo " "$TMP/with.txt" && grep -q -- "--source-ref refs/tags/v9.9.9-rc.1 --deny" "$TMP/with.txt"'
check "and asks GitHub for it when the release has no such file" \
  'k update --plan --release "$TMP/without.json" > "$TMP/without.txt" && grep -qF "knowledge-9.9.9-$target.zip --repo " "$TMP/without.txt" && ! grep -q "attestation.jsonl" "$TMP/without.txt"'
# What AGENTS.md offers a person is what the binary takes: the same groups, answers and options.
flat=$(tr -d '\r' < "$ROOT/AGENTS.md" | tr '\n' ' ' | tr -s ' ')
k rules packs | tr -d '\r' > "$TMP/packs.txt"
offered=$(tr -d '\r' < "$ROOT/AGENTS.md" | sed -n '/^| Group | What it holds |$/,/^$/s/^| `\([a-z-]*\)` |.*/\1/p' | sort)
known=$(sed -n '/^groups$/,/^questions$/p' "$TMP/packs.txt" | grep -v '(always in)' | sed -nE 's/^ +(in )? *([a-z-]+)  .*/\2/p' | sort)
check "AGENTS.md offers every rule group that is not always in, and no other" '[ -n "$known" ] && [ "$offered" = "$known" ]'
[ "$offered" = "$known" ] || printf '      offered: %s\n      known: %s\n' "$(echo $offered)" "$(echo $known)"
unsaid=""
for q in $(sed -nE 's/^ +([a-z]+=[a-z|-]+): .*/\1/p' "$TMP/packs.txt"); do # landing=main|branch|repository
  want=$(printf '%s' "$q" | sed -E 's/^([^|]*)\|([^|]*)\|([^|]*)$/`\1`, `\2` or `\3`/')
  case "$flat" in *"$want"*) ;; *) unsaid="$unsaid $q" ;; esac
done
check "and every answer --choices takes" '[ "$(grep -cE "^ +[a-z]+=[a-z|-]+: " "$TMP/packs.txt")" = 3 ] && [ -z "$unsaid" ]'
[ -z "$unsaid" ] || printf '      %s\n' $unsaid
k setup --help > "$TMP/setup.help" 2>&1
odd=""
for o in $(grep -E '^ *knowledge setup ' "$ROOT/AGENTS.md" | grep -oE -- '--[a-z-]+' | sort -u) --adopt --keep-output-style; do
  grep -qF -- "$o" "$TMP/setup.help" || odd="$odd $o"
done
check "and only options setup knows" '[ -z "$odd" ]'
[ -z "$odd" ] || printf '      %s\n' $odd
# The setup adds no group by itself, so the step that names them has to name the one nobody is asked about.
check "the step that plans the setup names conversation-tr" \
  'sed -n "/^### 4\. /,/^### 5\. /p" "$ROOT/AGENTS.md" | grep -q "conversation-tr"'
example=$(tr -d '\r' < "$ROOT/AGENTS.md" | sed -n 's/^> \{0,1\}//p' | wc -c)
check "the example summary keeps the summary's own limit" '[ "$example" -gt 500 ] && [ "$example" -le 1200 ]'
# A text sent right before a question was cut to one line, and a person said yes to a summary that never
# showed (2026-12-14). It is the question now, and a question shows Markdown as it is typed.
check "the summary is the question itself, its example plain text that ends in the question" \
  'printf "%s" "$flat" | grep -q "The summary is the text of the question itself" && tr -d "\r" < "$ROOT/AGENTS.md" | sed -n "s/^> //p" | tail -n 1 | grep -qx "Shall I do all of this?" && ! grep "^>" "$ROOT/AGENTS.md" | grep -q "[\`*]"'
check "both skills put the diff into the question that asks" \
  'grep -q "It stands in the question itself" "$ROOT/skills/knowledge-interview/SKILL.md" && grep -q "question that asks for it holds the edit as one diff" "$ROOT/skills/knowledge/SKILL.md"'
check "update --apply is refused with the reason" \
  '! k update --apply x > "$TMP/ua.txt" 2>&1 && grep -q "not built" "$TMP/ua.txt"'
unset KNOWLEDGE_HOME

# --- S9.5: the release key and docs/verify.md's commands -----------------------------------------
AS="$ROOT/allowed_signers"
check "allowed_signers is one ed25519 key, for file signatures only" \
  '[ "$(grep -cv "^[[:space:]]*$" "$AS")" = 1 ] && grep -qE "^atlasatakahraman namespaces=\"file\" ssh-ed25519 [A-Za-z0-9+/=]+ knowledge-release$" "$AS"'
awk '{print $3, $4}' "$AS" > "$TMP/release.pub"
fp=$(ssh-keygen -lf "$TMP/release.pub" 2>/dev/null | awk '{print $2}')
check "docs/verify.md names that key and its fingerprint" \
  '[ -n "$fp" ] && grep -qF "$fp" "$ROOT/docs/verify.md" && grep -qF "$(cat "$AS")" "$ROOT/docs/verify.md"'
# verify.md's own command, against a throwaway key: a good signature passes, and a changed
# SHA256SUMS or a signature for another namespace (a commit's) does not.
# macOS has shasum, not sha256sum; verify.md says so.
SUM=sha256sum; command -v sha256sum > /dev/null || SUM="shasum -a 256"
mkdir "$TMP/sig" && (
  cd "$TMP/sig" || exit 1
  ssh-keygen -q -t ed25519 -N "" -C fixture -f k < /dev/null
  printf 'x' > a.zip
  printf '%s  a.zip\n' "$($SUM a.zip | cut -c1-64)" > SHA256SUMS
  printf 'atlasatakahraman namespaces="file" %s\n' "$(cat k.pub)" > allowed_signers
  ssh-keygen -Y sign -f k -n file SHA256SUMS < /dev/null
  cp SHA256SUMS commit && ssh-keygen -Y sign -f k -n git commit < /dev/null
) > /dev/null 2>&1
sigv() { ssh-keygen -Y verify -f "$TMP/sig/allowed_signers" -I atlasatakahraman -n file -s "$1" < "$2" > /dev/null 2>&1; }
check "verify.md's signature command passes a good signature" 'sigv "$TMP/sig/SHA256SUMS.sig" "$TMP/sig/SHA256SUMS"'
check "and fails a changed SHA256SUMS" \
  'cp "$TMP/sig/SHA256SUMS" "$TMP/sig/bad" && echo x >> "$TMP/sig/bad" && ! sigv "$TMP/sig/SHA256SUMS.sig" "$TMP/sig/bad"'
check "and fails the same key's signature for a commit (namespace git)" \
  '[ -f "$TMP/sig/commit.sig" ] && ! sigv "$TMP/sig/commit.sig" "$TMP/sig/SHA256SUMS"'
check "verify.md's checksum command passes the archive and fails a changed one" \
  '(cd "$TMP/sig" && grep -F "  a.zip" SHA256SUMS | $SUM -c - > /dev/null && printf y > a.zip && ! grep -F "  a.zip" SHA256SUMS | $SUM -c - > /dev/null 2>&1)'

# --- The session-start pull: uncommitted changes block only a merge that touches them ------------
# Two .docx nobody commits kept the real vault's pull skipped every session (2026-11-25).
P="$TMP/pull"
pg() { git -C "$1" -c user.name=check -c user.email=check@example.invalid -c core.hooksPath= "${@:2}"; }
# The fixture HOME has no git identity, and the records sync commits before the pull runs.
export KNOWLEDGE_HOME="$TMP/pullhome" GIT_AUTHOR_NAME=check GIT_COMMITTER_NAME=check \
  GIT_AUTHOR_EMAIL=check@example.invalid GIT_COMMITTER_EMAIL=check@example.invalid
mkdir -p "$KNOWLEDGE_HOME"
cp -R "$ROOT/template" "$P.seed"
{ pg "$P.seed" init -q -b main && pg "$P.seed" add -A && pg "$P.seed" commit -q -m seed
  git clone -q --bare "$P.seed" "$P.git" && git clone -q "$P.git" "$P.vault" && git clone -q "$P.git" "$P.other"; } 2>/dev/null
printf '{"vault": "%s", "devRoot": "%s"}\n' "$(native "$P.vault")" "$(native "$TMP/nodev")" > "$KNOWLEDGE_HOME/config.json"
upstream() { printf '%s\n' "$2" >> "$P.other/$1" && pg "$P.other" add -A && pg "$P.other" commit -q -m "$1" && pg "$P.other" push -q; }
upstream 00-Meta/Conventions.md 'from the other boot'
printf 'mine, uncommitted\n' >> "$P.vault/00-Meta/Identity.md"
out=$(k hook session --harness claude < /dev/null 2>&1)
check "a change elsewhere: the pull runs, the uncommitted edit stays" \
  'grep -q "from the other boot" "$P.vault/00-Meta/Conventions.md" && grep -q "mine, uncommitted" "$P.vault/00-Meta/Identity.md" && ! printf "%s" "$out" | grep -q "PULL skipped"'
if command -v gitleaks > /dev/null; then
upstream 00-Meta/Identity.md 'the other boot edits it too'
# The records sync commits this session's records first, so the overlap meets its rebase path too:
# an autostash there popped back into conflict markers before the path check (2026-11-25).
out=$(LANG=tr_TR.UTF-8 LANGUAGE=tr k hook session --harness claude < /dev/null 2>&1)
check "a change to the same file: skipped and said, under a translated git too" \
  'printf "%s" "$out" | grep -q "VAULT PULL skipped: incoming commits touch files with uncommitted changes"'
check "and nothing merged: origin's commit stays out, the edit is whole, no stash, no records failure" \
  '! pg "$P.vault" merge-base --is-ancestor origin/main HEAD && grep -q "mine, uncommitted" "$P.vault/00-Meta/Identity.md" && ! grep -q "^<<<<<<<" "$P.vault/00-Meta/Identity.md" && [ -z "$(pg "$P.vault" stash list)" ] && ! printf "%s" "$out" | grep -q "RECORDS FAILING"'
else
  echo "SKIP  a change to the same file: the records sync commits nothing without gitleaks"
fi

# --- A vault's records start at its first commit --------------------------------------------------
# A new vault opened with 30 notes about the engine's own last days, 8 install answers as decisions,
# and a doctor that failed over its first commit (2026-12-14). Commits are dated apart: "newer than
# the vault" means a later second.
B="$TMP/birth"; now=$(date +%s)
export KNOWLEDGE_HOME="$TMP/birthhome"
mkdir -p "$KNOWLEDGE_HOME" "$TMP/birthdev/proj" "$TMP/noclaude"
cp -R "$ROOT/template" "$B"
printf '{"vault": "%s", "devRoot": "%s"}\n' "$(native "$B")" "$(native "$TMP/birthdev")" > "$KNOWLEDGE_HOME/config.json"
at() { GIT_AUTHOR_DATE="@$((now - $2)) +0000" GIT_COMMITTER_DATE="@$((now - $2)) +0000" pg "$1" commit -q --allow-empty -m "$3"; } # <repo> <seconds ago> <subject>
notes() { grep -rl "$(git -C "${2:-$TMP/birthdev/proj}" rev-parse --short "$1")" "$B/50-Ops/Commits" 2> /dev/null | wc -l | tr -d ' '; } # <commit> [<repo>]
commits_ok() { k doctor --json --only commits | grep -q '"ok":true'; }
pg "$B" init -q -b main; pg "$TMP/birthdev/proj" init -q -b main
at "$TMP/birthdev/proj" 7200 older
k post-bash
check "a vault with no commit yet records nothing, and the doctor does not ask for it" '[ "$(notes HEAD)" = 0 ] && commits_ok'
pg "$B" add -A 2> /dev/null; at "$B" 3600 'chore: new vault'
k post-bash
check "nor its first commit, nor a project's older one" '[ "$(notes HEAD)" = 0 ] && [ "$(notes HEAD "$B")" = 0 ] && commits_ok'
at "$TMP/birthdev/proj" 60 newer
check "a commit after it is missed by the doctor until it has its note" '! commits_ok && k post-bash && [ "$(notes HEAD)" = 1 ] && commits_ok'
k post-bash --backfill 2020-01-01
check "--backfill still takes the older ones" '[ "$(notes HEAD~1)" = 1 ] && [ "$(notes HEAD "$B")" = 1 ]'
asked() { printf '{"type":"user","uuid":"%s","timestamp":"%s","message":{"role":"user","content":[]},"toolUseResult":{"questions":[{"question":"%s?","options":[{"label":"yes"}]}],"answers":{"%s?":"yes"}}}\n' "$1" "$2" "$1" "$1"; }
{ asked during-install 2020-01-01T00:00:00.000Z; asked after-install 2099-01-01T00:00:00.000Z; } > "$TMP/asked.jsonl"
printf '#!/bin/sh\nexit 1\n' > "$TMP/noclaude/claude"; chmod +x "$TMP/noclaude/claude" # no flush reaches the real one
# The session that installs git has none on its PATH: the vault's birth is unknown to it, and it saved all
# nine answers of an install (2026-12-14). No `k` here, whose timeout is on the PATH left out.
PATH="$TMP/noclaude" "$BIN" flush no-git "$(native "$TMP")" --transcript "$(native "$TMP/asked.jsonl")" > /dev/null 2>&1
check "with no git on PATH no answer is filed, since none can be dated against the vault" \
  '! grep -qs "install" "$B/50-Ops/decisions.jsonl"'
PATH="$TMP/noclaude:$PATH" k flush birth-check "$(native "$TMP")" --transcript "$(native "$TMP/asked.jsonl")" > /dev/null 2>&1
check "an answer given during the install is no decision, one given later is" \
  'grep -q "after-install" "$B/50-Ops/decisions.jsonl" && ! grep -q "during-install" "$B/50-Ops/decisions.jsonl"'
unset KNOWLEDGE_HOME

rm -rf "$TMP"
echo
if [ "$fails" = 0 ]; then echo "stage 9: all checks pass"; else echo "stage 9: $fails check(s) FAIL"; exit 1; fi
