#!/usr/bin/env bash
# The rule groups' runnable check: `setup --packs`, `--choices` and the output style on a new vault,
# `rules packs`, `rules add` and each of its refusals, and that template/'s own rules are the ones
# `setup` writes with no option. Every vault gets a fixture HOME of its own, so the real one never
# moves. Builds nothing. Run from the repo root:
#   bash checks/packs.sh target/release/knowledge
# After a change in packs/, this writes template/'s rules again:
#   bash checks/packs.sh target/release/knowledge --write
set -u
BIN=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
ROOT=$(cd "$(dirname "$0")/.." && pwd)
fails=0
pass() { echo "PASS  $1"; }
fail() { echo "FAIL  $1"; fails=$((fails + 1)); }
check() { if eval "$2"; then pass "$1"; else fail "$1"; fi; }
native() { if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi; }

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
export KNOWLEDGE_BIN="$BIN" TMPDIR="$TMP" TMP TEMP="$TMP" # failures land in temp
unset KNOWLEDGE_CONFIG KNOWLEDGE_HOME XDG_CONFIG_HOME CLAUDE_CONFIG_DIR CLAUDE_INVOKED_BY
k() { "$BIN" "$@"; }

# The skeleton as this working tree has it, as in stage-9.sh.
SK="$TMP/sk"
mkdir -p "$SK"
for d in skills githooks template claude; do cp -R "$ROOT/$d" "$SK/$d"; done
cp "$ROOT/Cargo.toml" "$SK/"
git -C "$SK" init -q
ver=$(sed -n 's/^ *"version": "\(.*\)",$/\1/p' "$ROOT/claude/.claude-plugin/plugin.json")

# A HOME with the plugin recorded as installed, so setup never runs the real `claude plugin`.
home() {
  export HOME="$TMP/$1/home" USERPROFILE="$TMP/$1/home"
  V="$TMP/$1/vault"
  NOTE="$V/00-Meta/Hard-Rules.md" LOCK="$V/00-Meta/rules.lock" SET="$HOME/.claude/settings.json"
  mkdir -p "$HOME/.claude/plugins"
  printf '{"knowledge": {"source": {"source": "git", "url": "fixture"}}}\n' > "$HOME/.claude/plugins/known_marketplaces.json"
  printf '{"version": 2, "plugins": {"knowledge@knowledge": [{"scope": "user", "version": "%s"}]}}\n' "$ver" > "$HOME/.claude/plugins/installed_plugins.json"
  printf '[user]\n\tname = check\n\temail = check@example.invalid\n' > "$HOME/.gitconfig"
}
s() { k setup --harness claude "$@" --vault "$(native "$V")" --dev "$(native "$TMP/dev")" --skeleton "$(native "$SK")"; }
plan_id() { printf '%s\n' "$1" | tail -n 1 | sed -n 's/^plan \([0-9a-f]\{16\}\)$/\1/p'; }
# A new vault: `vault <name> [setup's options]`. Its plan stays in $plan.
vault() {
  home "$1"
  shift
  plan=$(s --plan "$@" 2>&1)
  id=$(plan_id "$plan")
  s --apply "${id:-none}" "$@" > "$TMP/apply.txt" 2>&1 && [ -f "$LOCK" ] || { fail "setup $* applies"; sed 's/^/      /' "$TMP/apply.txt"; }
}
undated() { sed -E 's/20[0-9]{2}-[0-9]{2}-[0-9]{2}/DAY/g' "$1"; }
# A lock or note as a set of lines: the same rules and guards in any order.
bag() { undated "$1" | sed 's/,$//' | LC_ALL=C sort; }
sections() { sed -n 's/^## //p' "$NOTE" | tr '\n' '|'; }
VAULT_CHECKS=vault-index,retrieval,frontmatter,links,pointers,reach,commits,priming,priming-size,rules,portable
healthy() {
  k rules check > /dev/null 2>&1 && k doctor --repair > /dev/null 2>&1 &&
    k doctor --json --only "$VAULT_CHECKS" > "$TMP/doctor.json" 2>&1 || { sed 's/^/      /' "$TMP/doctor.json" | head -n 20; false; }
}
says() { printf '{"tool_name":"Bash","tool_input":{"command":"%s"},"cwd":"%s"}' "$1" "$(native "$V")" | k hook pre-tool --harness claude 2>/dev/null; }

# --- The default, which is template/ too -----------------------------------------------------------
vault default
T="$ROOT/template/00-Meta"
if [ "${2:-}" = --write ]; then
  made=$(sed -n 's/^created: //p' "$T/Hard-Rules.md" | tr -d '\r')
  sed "s/^created: .*/created: $made/" "$NOTE" > "$T/Hard-Rules.md"
  cp "$LOCK" "$T/rules.lock"
  echo "wrote template/00-Meta/Hard-Rules.md and rules.lock"
fi
# A Windows checkout has CRLF here: text is compared, not line endings.
check "template/'s rules are what setup writes with no option (else run this with --write)" \
  '[ "$(undated "$NOTE")" = "$(undated "$T/Hard-Rules.md" | tr -d "\r")" ] && [ "$(cat "$LOCK")" = "$(tr -d "\r" < "$T/rules.lock")" ]'
check "with no option: the core and the suggested groups, in the note's order" \
  '[ "$(sections)" = "Conversation|Tooling|Code|Git|Questions and reports|Verification|Safety|Knowledge|Dependencies and licensing|Working preferences|Related|" ]'
check "the default vault passes its own and the doctor's checks" 'healthy'
check "the default rules stay inside 20,480 bytes" '[ "$(wc -c < "$NOTE")" -le 20480 ]'
check "the first commit holds the rules and its body names them" \
  'git -C "$V" show HEAD:00-Meta/rules.lock | cmp -s - "$LOCK" && git -C "$V" log -1 --format=%b | tr "\n" " " | grep -q "with the rules code, git, honesty, verify, deps beside the core"'
check "no other text stays unfilled by setup: no {{…}} in the note" '! grep -q "{{" "$NOTE"'
for w in "bun add zod" "bun install zod" "bun i zod" "npm add zod" "npm install zod" "pnpm install zod" "pnpm i zod" \
  "pip3 install requests" "python3.12 -m pip install requests" "uv pip install requests"; do
  check "the default guards: $w asks" 'says "$w" | grep -q "\"permissionDecision\":\"ask\""'
done
check "the default guards: an install that names nothing prints nothing" '[ -z "$(says "bun install")$(says "npm install")$(says "pnpm i")" ]'
check "the output style is set where none was" 'grep -q "\"outputStyle\": \"Proactive\"" "$SET" && printf "%s" "$plan" | grep -q "outputStyle = Proactive"'

# --- What was picked is what is written -------------------------------------------------------------
vault none --packs none
check "--packs none is the core alone" \
  '[ "$(sections)" = "Conversation|Tooling|Safety|Knowledge|Working preferences|Related|" ]'
check "the core alone passes its own and the doctor's checks" 'healthy'

ALL=conversation-tr,code,git,honesty,verify,deps,process,bun,tailwind,shadcn
SAID='landing=branch,tests=finished,subagents=asked,icons=Lucide'
vault all --packs "$ALL" --choices "$SAID" --keep-output-style
check "every group passes its own and the doctor's checks" 'healthy'
check "--keep-output-style leaves the style alone" '! grep -q outputStyle "$SET" && ! printf "%s" "$plan" | grep -q outputStyle'
check "answers take the blank's place" '! grep -q "FILL" "$NOTE" && grep -q "^- \*\*Icons come from Lucide\.\*\*" "$NOTE"'
bag "$NOTE" > "$TMP/all.note"
bag "$LOCK" > "$TMP/all.lock"
cp "$NOTE" "$TMP/all.md"
vault order --packs shadcn,bun,deps,git,tailwind,process,verify,code,honesty,conversation-tr --choices 'icons=Lucide,tests=finished,subagents=asked,landing=branch'
check "the order given does not matter" '[ "$(undated "$NOTE")" = "$(undated "$TMP/all.md")" ]'

# --- The plan's id is the choice's ------------------------------------------------------------------
home ids
ids=""
for o in "" "--packs none" "--packs code" "--choices landing=main" "--choices landing=branch" "--keep-output-style"; do
  ids="$ids$(plan_id "$(s --plan $o)")
"
done
check "a group, a choice and the style each move the plan's id" \
  '[ "$(printf "%s" "$ids" | grep -c .)" = 6 ] && [ "$(printf "%s" "$ids" | sort -u | grep -c .)" = 6 ]'
one=$(printf '%s' "$ids" | sed -n 2p)
s --apply "$one" --packs code > "$TMP/stale.txt" 2>&1; code=$?
check "--apply refuses the id of another choice, and makes no vault" '[ $code != 0 ] && [ ! -e "$V" ]'
refuses() { ! s --plan "$@" > "$TMP/no.txt" 2>&1 || grep -q "^  FAIL " "$TMP/no.txt"; }
for o in "--pack code" "--packs cod" "--packs none,code" "--packs head" "--packs code git" "--choices landing=mian" \
  "--choices landing" "--choices colour=red" "--choices landing=main,landing=branch" "--choices icons=" "--keep-output-stile"; do
  check "setup refuses: $o" 'refuses $o && [ -z "$(plan_id "$(cat "$TMP/no.txt")")" ]'
done
for name in 'a**b' '[a](b)' '<b>' 'a`b' "a
- **b**" "$(printf 'a%.0s' $(seq 61))"; do
  check "an icon name that is more than a name is refused: $(printf '%s' "$name" | head -n 1 | cut -c1-12)" 'refuses --choices "icons=$name"'
done

# --- The style where there is one -------------------------------------------------------------------
home style
printf '{\n  "outputStyle": "Explanatory",\n  "model": "fixture"\n}\n' > "$SET"
plan=$(s --plan)
s --apply "$(plan_id "$plan")" > /dev/null 2>&1
check "a style that is set stays, and so does every other key" \
  'grep -q "\"outputStyle\": \"Explanatory\"" "$SET" && grep -q "\"model\": \"fixture\"" "$SET" && grep -q knowledge_bin "$SET" && ! printf "%s" "$plan" | grep -q "outputStyle ="'

# --- rules packs ------------------------------------------------------------------------------------
home empty
check "rules packs works before there is a vault" \
  'k rules packs | grep -q "no vault yet" && k rules packs --json | grep -q "\"here\": null"'
vault add --packs none
check "rules packs marks what this vault has" \
  'k rules packs | grep -qE "^  in +tooling " && k rules packs | grep -qE "^ {6}git " && ! k rules packs | grep -qE "^  in +landing="'

# --- rules add: each group in turn makes the vault that had them all --------------------------------
ok=yes
for g in $(printf '%s' "$ALL" | tr ',' ' '); do
  k rules add "$g" > "$TMP/add.txt" 2>&1 && k rules check > /dev/null 2>&1 || { ok="$g"; sed 's/^/      /' "$TMP/add.txt"; }
done
check "rules add takes each group in turn, and the lock matches after each" '[ "$ok" = yes ]'
check "and the questions, one by one, the blank first" \
  'k rules add --choices landing=branch > /dev/null && k rules add --choices tests=finished,subagents=asked > /dev/null && k rules add --choices icons=Lucide > /dev/null'
bag "$NOTE" > "$TMP/add.note"
bag "$LOCK" > "$TMP/add.lock"
# The order differs, and so do the blank lines between the sections.
check "they end in the rules and guards of a vault made with all of them" \
  'grep . "$TMP/add.note" | cmp -s - <(grep . "$TMP/all.note") && cmp -s "$TMP/add.lock" "$TMP/all.lock"'
check "that vault passes the doctor's checks" 'healthy'
check "§ Related is still last, after the preferences" '[ "$(sections | sed "s/.*|\([^|]*|[^|]*|\)$/\1/")" = "Working preferences|Related|" ]'
check "a guard it added answers" 'says "bunx shadcn" | grep -q "\"permissionDecision\":\"deny\""'
check "and the question before the next change" 'says "knowledge rules add git" | grep -q "\"permissionDecision\":\"ask\""'
check "rules packs marks them all now" '! k rules packs | grep -qE "^ {6}[a-z]"'

# --- rules add: what it refuses changes nothing ------------------------------------------------------
vault refuse --packs git --choices landing=main
unchanged() { # what, a pattern in the answer, the arguments
  local what=$1 want=$2 before
  shift 2
  before=$(cat "$NOTE" "$LOCK" | cksum)
  k rules add "$@" > "$TMP/no.txt" 2>&1
  local code=$?
  check "rules add refuses $what, and changes nothing" \
    '[ '$code' != 0 ] && grep -qF -e "$want" "$TMP/no.txt" && [ "$(cat "$NOTE" "$LOCK" | cksum)" = "$before" ]'
  grep -qF -e "$want" "$TMP/no.txt" || sed 's/^/      /' "$TMP/no.txt"
}
unchanged "nothing at all" "takes a group or --choices"
unchanged "a group it does not know" "no rule group" code cod
unchanged "a part of the frame" "no rule group" related
unchanged "a group that is there" "is in these rules already" code git
unchanged "a group that is always there" "is in these rules already" tooling
unchanged "a question already answered" "is answered already" --choices landing=branch
unchanged "an option it does not know" "unknown switch" code --choice landing=main
cp "$LOCK" "$TMP/lock"
sed 's/"rules-files"/"dependency-add"/' "$TMP/lock" > "$LOCK"
unchanged "a guard id that is taken" "a guard \`dependency-add\`" deps
cp "$TMP/lock" "$LOCK"
cp "$NOTE" "$TMP/note"
printf '\n- **My own rule.** Added by hand.\n' >> "$NOTE"
unchanged "a note that differs from its lock" "differs from" code
cp "$TMP/note" "$NOTE"
# The guard without the new verb: `"add"` out of its words.
awk '/"rules",$/ { held = $0; next } held != "" { if ($0 ~ /^ *"add"$/) sub(/"add"/, "\"lock\""); print held; held = "" } { print }' "$TMP/lock" > "$LOCK"
unchanged "a vault where no guard asks for it" "knowledge rules guard add --rule" code
cp "$TMP/lock" "$LOCK"
check "put back, the same vault takes the group" 'k rules add code > /dev/null && k rules check > /dev/null'

vault crlf --packs none
awk '{ printf "%s\r\n", $0 }' "$NOTE" > "$TMP/note" && cp "$TMP/note" "$NOTE"
check "a CRLF note keeps its line endings" \
  'k rules add bun git --choices tests=asked > /dev/null && k rules check > /dev/null && [ "$(wc -l < "$NOTE" | tr -d " ")" = "$(tr -cd "\r" < "$NOTE" | wc -c | tr -d " ")" ]'
check "setup on a vault that exists names rules add, and gives no plan to apply" \
  's --plan --packs code > "$TMP/no.txt" 2>&1; grep -q "^  FAIL .*knowledge rules add <group>" "$TMP/no.txt" && [ -z "$(plan_id "$(cat "$TMP/no.txt")")" ]'

# --- A group out by hand, as docs/verbs.md says --------------------------------------------------------
vault hand --packs git,deps
awk '/^## /{ out = ($0 == "## Git") } !out' "$NOTE" > "$TMP/note" && cp "$TMP/note" "$NOTE"
cp "$LOCK" "$TMP/lock"
check "rules lock names a guard whose rule is gone, and writes nothing" \
  '! k rules lock > "$TMP/no.txt" 2>&1 && grep -q "guards name no rule in .*: push" "$TMP/no.txt" && cmp -s "$LOCK" "$TMP/lock"'
awk '/^    \{$/ { b = $0; next } b != "" { b = b "\n" $0; if ($0 ~ /^    \},?$/) { if (b !~ /"id": "push"/) print b; b = "" } next } { print }' "$TMP/lock" > "$LOCK"
check "without that guard it locks, and the vault is healthy" 'k rules lock > /dev/null && healthy && ! says "git push" | grep -q permissionDecision'
check "and the group can come back" 'k rules add git > /dev/null && says "git push" | grep -q "\"ask\""'

# --- A vault from 0.13.2's template, its rules untouched ---------------------------------------------
vault old --packs none
if git -C "$ROOT" show v0.13.2:template/00-Meta/Hard-Rules.md > "$TMP/old.md" 2>/dev/null &&
  git -C "$ROOT" show v0.13.2:template/00-Meta/rules.lock > "$TMP/old.lock" 2>/dev/null; then
  cp "$TMP/old.md" "$NOTE"
  cp "$TMP/old.lock" "$LOCK"
  unchanged "a vault from 0.13.2 until its guard asks" "knowledge rules guard add --rule" conversation bun
  line=$(sed -n 's/^  knowledge \(rules guard add .*\)/\1/p' "$TMP/no.txt")
  check "the line it prints adds that guard as it stands" 'eval "k $line" > /dev/null'
  check "then it takes conversation and bun" 'k rules add conversation bun > /dev/null && healthy'
  check "and keeps every line 0.13.2 wrote" '[ -z "$(LC_ALL=C comm -23 <(LC_ALL=C sort "$TMP/old.md") <(LC_ALL=C sort "$NOTE"))" ]'
else
  echo "SKIP  a vault from 0.13.2: this checkout has no tag v0.13.2"
fi

echo
if [ "$fails" = 0 ]; then echo "packs: all checks pass"; else echo "packs: $fails check(s) FAIL"; exit 1; fi
