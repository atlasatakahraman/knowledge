#!/usr/bin/env bash
# The runnable check of `knowledge grep` and `knowledge files` (agent shell plan, Stage 1), on fixture
# checkouts in a temp folder. Builds nothing. Run from the repo root:
#   bash checks/verbs.sh target/release/knowledge
set -u
BIN=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
fails=0
pass() { echo "PASS  $1"; }
fail() { echo "FAIL  $1"; fails=$((fails + 1)); }
check() { if eval "$2"; then pass "$1"; else fail "$1"; fi; }

TMP=$(mktemp -d)
export KNOWLEDGE_HOME="$TMP/home" HOME="$TMP/user" USERPROFILE="$TMP/user"
unset KNOWLEDGE_CONFIG
mkdir -p "$KNOWLEDGE_HOME" "$HOME"
WINDOWS=""; command -v cygpath >/dev/null 2>&1 && WINDOWS=1
native() { if [ -n "$WINDOWS" ]; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
g() { git -c user.name=check -c user.email=check@example.invalid -c core.hooksPath= -c core.autocrlf=false -c core.symlinks=true "$@"; }
# link <folder> <name>: a folder link. On Windows a junction, which needs no privilege.
link() {
  if [ -n "$WINDOWS" ]; then
    MSYS2_ARG_CONV_EXCL='*' cmd /c mklink /J "$(cygpath -w "$2")" "$(cygpath -w "$1")" >/dev/null
  else
    ln -s "$1" "$2"
  fi
}

# gives <label> <exit code> <stdout> <arguments...>: the whole stdout, lines as \n, compared exactly.
# What it wrote to stderr is in $ERR.
gives() {
  local label=$1 code=$2 want got
  want=$(printf '%b' "$3")
  shift 3
  got=$("$BIN" "$@" 2>"$TMP/err" </dev/null)
  local had=$?
  ERR=$(cat "$TMP/err")
  if [ "$had" = "$code" ] && [ "$got" = "$want" ]; then
    pass "$label"
  else
    fail "$label"
    printf '      exit %s, wanted %s\n      got    %q\n      wanted %q\n      stderr %q\n' "$had" "$code" "$got" "$want" "$ERR"
  fi
}
# says <label> <text>: the last `gives` wrote this on stderr.
says() { case $ERR in *"$2"*) pass "$1" ;; *) fail "$1"; printf '      stderr %q\n' "$ERR" ;; esac; }

# --- the fixture ---------------------------------------------------------------------------------
R="$TMP/repo"
mkdir -p "$R/src/deep" "$R/docs" "$R/dir" "$TMP/outside"
cd "$R" || exit 2
printf 'fn main() {\n    let one = 1;\n}\n\nfn other() {\n    argv();\n}\n' >main.rs
printf 'Fault here\nfaulty, fault, fault!\nnothing\n' >src/lib.rs
printf 'alder\n' >src/deep/tree.rs
printf '[package]\nname = "alder"\n' >Cargo.toml
printf 'a1\na2\na3\nbirch\nb1\nb2\nb3\nb4\nbirch\nc1\n' >docs/context.md
printf 'one;\r\ntwo\r\nthree;\r\n' >docs/crlf.txt
printf '\xEF\xBB\xBFcedar first\n' >docs/bom.txt
printf 'cedar\0dogwood\n' >docs/data.bin
printf 'url /repos/x\n' >docs/routes.txt
printf '%05000d elm %05000d\n' 0 0 >docs/long.txt
printf 'fir \033]0;title\007 \302\2332J end\n' >docs/escape.txt
printf 'use --help for help\n' >docs/usage.txt
printf 'gone hazel\n' >gone.txt
printf 'inside hornbeam\n' >dir/inside.txt
for i in $(seq 201); do echo "juniper $i"; done >docs/many.txt
for f in a b -; do echo larch >"docs/class$f.txt"; done
printf 'node_modules/\nout/\n*.log\n' >.gitignore
g init -q . && g add -A
# On Windows a checkout has a plain file where the index has a symlink; here one on every system.
blob=$(printf '../outside/secret.txt' | g hash-object -w --stdin)
g update-index --add --cacheinfo "120000,$blob,link.txt"
g commit -qm fixture
printf 'linden\n' >link.txt
# Not tracked.
mkdir -p node_modules/dep out/deep target new
echo 'maple ignored' >node_modules/dep/index.js
echo 'maple built' >out/deep/built.txt
echo 'maple target' >target/built.txt
echo 'maple log' >run.log
echo 'maple new' >new/new.txt
rm gone.txt
# The index still has dir/inside.txt, and dir now leads out of the checkout.
echo 'outside hornbeam' >"$TMP/outside/inside.txt"
rm dir/inside.txt && rmdir dir && link "$TMP/outside" "$R/dir"

# --- which files ---------------------------------------------------------------------------------
gives "a tracked file is found" 0 'main.rs:1: fn main() {' grep 'fn main'
gives "no path reads the current folder, '.' the same" 0 'main.rs:1: fn main() {' grep 'fn main' .
gives "an untracked file is not found" 1 '' grep 'maple'
says "and an empty answer says --all" '--all searches untracked'
gives "--all finds it, and everything ignored" 0 \
  'new/new.txt:1: maple new\nnode_modules/dep/index.js:1: maple ignored\nout/deep/built.txt:1: maple built\nrun.log:1: maple log\ntarget/built.txt:1: maple target' grep maple --all
gives "a named folder with no tracked file is walked" 0 'out/deep/built.txt:1: maple built' grep maple out
gives "a named build folder too" 0 'target/built.txt:1: maple target' grep maple target
gives "a named file is read, tracked or not" 0 'run.log:1: maple log' grep maple run.log
gives "a tracked file deleted on disk is not listed" 1 '' files gone.txt
check "and is no error" '! grep -q opened "$TMP/err"'
gives "a tracked symlink is not read" 1 '' grep linden
gives "nor a file behind a folder that became a link" 1 '' grep hornbeam
gives "nor listed" 1 '' files inside.txt
gives "nor by --all" 1 '' grep hornbeam --all
gives "a folder in the checkout" 0 'src/deep/tree.rs:1: alder' grep alder src
gives "two paths, in path order" 0 'Cargo.toml:2: name = "alder"\nsrc/deep/tree.rs:1: alder' grep alder src Cargo.toml
gives "a folder inside another named one counts once" 0 'src/deep/tree.rs\nsrc/lib.rs' files '*.rs' src src/deep
gives "in either order" 0 'src/deep/tree.rs\nsrc/lib.rs' files '*.rs' src/deep src
gives "for grep too" 0 'src/deep/tree.rs:1' grep alder src src/deep --count
gives "and when both are walked" 0 'out/deep/built.txt:1' grep maple out out/deep --count
gives "one folder spelled two ways counts once" 0 'src/deep/tree.rs\nsrc/lib.rs' files '*.rs' src ./src
gives "a file beside its folder too" 0 "./src/lib.rs:2" grep fault src ./src/lib.rs src/lib.rs --count
gives "a glob is matched from each folder named" 0 'src/deep/tree.rs' files 'deep/*.rs' src src/deep
cd src/deep || exit 2
gives "'..' from a folder inside" 0 '../lib.rs:1: Fault here' grep 'Fault here' ..
gives "'../..' reaches the checkout's top" 0 '../../main.rs:1: fn main() {' grep 'fn main' ../..
cd "$R" || exit 2
[ -z "$WINDOWS" ] || gives "a path in another case, on Windows" 0 'SRC/deep/tree.rs:1: alder' grep alder SRC
gives "an absolute path" 0 "$(native "$R")/main.rs:1: fn main() {" grep 'fn main' "$(native "$R")"

g worktree add -q "$TMP/tree" 2>/dev/null
echo 'maple new' >"$TMP/tree/new.txt"
(cd "$TMP/tree" && "$BIN" grep 'fn main' && "$BIN" grep maple) >"$TMP/got" 2>/dev/null
check "a worktree has its own tracked files" '[ "$(cat "$TMP/got")" = "main.rs:1: fn main() {" ]'

# A folder that is no checkout, with one in it.
mkdir -p "$TMP/walk/inner" "$TMP/walk/node_modules"
cd "$TMP/walk" || exit 2
echo oak >plain.txt; echo oak >node_modules/dep.js; echo oak >inner/kept.txt; echo oak >inner/out.log
printf '*.log\n' >inner/.gitignore
g -C inner init -q . && g -C inner add -A
gives "a folder that is no checkout is walked, a checkout in it by its own index" 0 \
  'inner/kept.txt:1: oak\nplain.txt:1: oak' grep oak
gives "--all walks all of it" 0 \
  'inner/kept.txt:1: oak\ninner/out.log:1: oak\nnode_modules/dep.js:1: oak\nplain.txt:1: oak' grep oak --all
gives "--all leaves .git out" 1 '' files HEAD --all
gives "a walk leaves a build folder out" 0 'plain.txt' files plain.txt
says "and says so" '1 left out (--all or its own name takes it in): node_modules/'
mkdir node_modules/dist; echo oak >node_modules/dist/built.js
gives "its own name takes all of it in" 0 'node_modules/dep.js\nnode_modules/dist/built.js' files '*.js' . node_modules
check "with nothing left to say" '[ -z "$ERR" ]'

# A checkout kept under a folder of such a name: what is new in it is walked as anywhere else.
mkdir -p "$TMP/dist/app/new/target" && cd "$TMP/dist/app" || exit 2
echo aspen >new/a.txt; echo aspen >new/target/b.txt; echo aspen >own.txt
g init -q . && g add own.txt
gives "a checkout under a dist folder keeps its own build folders out" 0 'new/a.txt' files '*.txt' new
says "and says so there too" 'left out'

# An index git would never write: a path that climbs out. And a checkout that names a program for
# git to start; its split index is one only git reads.
mkdir -p "$TMP/hostile/aa" && cd "$TMP/hostile" || exit 2
echo 'poplar' >aa/secret.txt; echo 'poplar' >"$TMP/secret.txt"; echo 'poplar' >own.txt
g init -q . && g add -A
perl -pe 's#aa/secret#../secret#' .git/index >"$TMP/index" && cp "$TMP/index" .git/index
gives "an index entry outside the checkout is not read" 0 'own.txt:1: poplar' grep poplar
mkdir -p "$TMP/monitor" && cd "$TMP/monitor" || exit 2
printf '#!/bin/sh\necho ran >>"%s/ran"\n' "$TMP" >"$TMP/monitor.sh" && chmod +x "$TMP/monitor.sh"
echo 'rowan' >own.txt
g init -q . && g add -A && g update-index --split-index
g config core.fsmonitor "$TMP/monitor.sh"
gives "a split index is read through git" 0 'own.txt:1: rowan' grep rowan
check "and a checkout's fsmonitor program is never started" '[ ! -e "$TMP/ran" ]'

# --- what matches --------------------------------------------------------------------------------
cd "$R" || exit 2
gives "no capital in the pattern: any case" 0 'src/lib.rs:1: Fault here\nsrc/lib.rs:2: faulty, fault, fault!' grep fault
gives "a capital: that case" 0 'src/lib.rs:1: Fault here' grep Fault
gives "the S of \\S is no capital" 0 'src/lib.rs:1: Fault here' grep 'fault\Shere|fault\s\S+$'
gives "(?-i) forces the case" 0 'src/lib.rs:2: faulty, fault, fault!' grep '(?-i)fault'
gives "a match does not cross a line" 1 '' grep 'fn main\(\)[^;]*argv'
gives "and the lines after such a match are still searched" 0 'main.rs:5: fn other() {' grep 'fn main\(\)[^;]*argv|fn other\(\) \{$'
gives "\\n finds nothing" 1 '' grep 'one = 1;\n'
says "and says why" 'inside one line'
gives "\$ is before the \\r of a CRLF line" 0 'docs/crlf.txt:1: one;\ndocs/crlf.txt:3: three;' grep ';$' docs/crlf.txt
gives "^ is after a byte-order mark" 0 'docs/bom.txt:1: cedar first' grep '^cedar'
gives "an empty line has its number" 0 'main.rs:4: ' grep '^$' main.rs
gives "a binary file found in a folder is left out" 1 '' grep dogwood
check "without a word" '! grep -q binary "$TMP/err"'
gives "a binary file named is left out" 1 '' grep dogwood docs/data.bin
says "and said" '1 binary, not searched: docs/data.bin'
check "a match far into a long line is in the cut" '"$BIN" grep elm docs/long.txt | grep -q "… *0* elm 0*…$"'
check "and the line is at most 200 characters" '[ "$("$BIN" grep elm docs/long.txt | sed "s/^[^ ]* //" | LC_ALL=C tr -d "\342\200\246" | wc -c)" -le 200 ]'

# --- globs ---------------------------------------------------------------------------------------
gives "a name glob, in every folder" 0 'main.rs\nsrc/deep/tree.rs\nsrc/lib.rs' files '*.rs'
gives "**/ stands for no folder too" 0 'main.rs\nsrc/deep/tree.rs\nsrc/lib.rs' files '**/*.rs'
gives "with a / it is the path, and * stays in one folder" 0 'src/lib.rs' files 'src/*.rs'
gives "** crosses folders" 0 'src/deep/tree.rs\nsrc/lib.rs' files 'src/**/*.rs'
gives "{a,b}" 0 'Cargo.toml\nmain.rs\nsrc/deep/tree.rs\nsrc/lib.rs' files '*.{rs,toml}'
gives "[ab]" 0 'docs/classa.txt\ndocs/classb.txt' files 'class[ab].txt'
gives "[!a]" 0 'docs/class-.txt\ndocs/classb.txt' files 'class[!a].txt'
gives "a - first in [!...] is no range" 0 'docs/classa.txt\ndocs/classb.txt' files 'class[!-].txt'
gives "a glob without a capital: any case" 0 'Cargo.toml' files cargo.toml
gives "a glob with one: that case" 1 '' files MAIN.rs
gives "--glob keeps" 0 'Cargo.toml:2: name = "alder"' grep alder --glob '*.toml'
gives "--glob '!' leaves out" 0 'src/deep/tree.rs:1: alder' grep alder --glob '!*.toml'
gives "a folder with everything in it" 0 'Cargo.toml:2: name = "alder"' grep alder --glob '!src'
gives "both, repeated" 0 'src/lib.rs' files '*.rs' src/lib.rs
gives "both, repeated, in grep" 0 'main.rs\nsrc/lib.rs' grep . --files --glob '*.rs' --glob '*.toml' --glob '!deep' --glob '!Cargo.*'
for bad in '[a' '{a,b' ''; do gives "the bad glob '$bad' is a fault" 2 '' files "$bad"; done

# --- arguments -----------------------------------------------------------------------------------
gives "-n is no pattern" 2 '' grep -n main
says "and is named" 'unknown switch -n'
gives "--foo is a fault" 2 '' grep main --foo
gives "in files too" 2 '' files '*.rs' --foo
gives "-- ends the switches" 0 'docs/usage.txt:1: use --help for help' grep -- --help docs
check "--help before it prints help" '"$BIN" grep --help | grep -q "knowledge grep"'
gives "a missing path is a fault" 2 '' grep main nowhere
says "and is named" 'nowhere'
gives "a bad pattern is a fault" 2 '' grep '('
gives "no pattern is a fault" 2 '' grep
gives "--count with --files is a fault" 2 '' grep main --count --files
gives "a / at the start reaches the pattern whole, from Git Bash too" 0 'docs/routes.txt:1: url /repos/x' grep /repos/
gives "and the glob" 0 'Cargo.toml' files /Cargo.toml
SECONDS=0
"$BIN" grep 'fn main' < <(sleep 6) >/dev/null
check "an open stdin is not waited for" '[ "$SECONDS" -lt 5 ]'

# --- output --------------------------------------------------------------------------------------
"$BIN" grep juniper >"$TMP/got" 2>"$TMP/err"
check "201 matches print 200" '[ "$(wc -l <"$TMP/got")" -eq 200 ]'
check "the first ones" '[ "$(tail -1 "$TMP/got")" = "docs/many.txt:200: juniper 200" ]'
check "and stderr says how many more" 'grep -q "^+1 more in 1 files" "$TMP/err"'
check "--limit 0 prints all" '[ "$("$BIN" grep juniper --limit 0 | wc -l)" -eq 201 ]'
gives "--limit 2" 0 'docs/many.txt:1: juniper 1\ndocs/many.txt:2: juniper 2' grep juniper --limit 2
gives "--limit holds for files" 0 'main.rs' files '*.rs' --limit 1
says "with its footer" '+2 more files'
gives "--count" 0 'docs/many.txt:201' grep juniper --count
gives "--files" 0 'src/lib.rs' grep fault --files
gives "--context 1: groups, with -- between" 0 \
  'docs/context.md-3- a3\ndocs/context.md:4: birch\ndocs/context.md-5- b1\n--\ndocs/context.md-8- b4\ndocs/context.md:9: birch\ndocs/context.md-10- c1' grep birch --context 1
gives "--context 2: groups that touch are one" 0 \
  'docs/context.md-2- a2\ndocs/context.md-3- a3\ndocs/context.md:4: birch\ndocs/context.md-5- b1\ndocs/context.md-6- b2\ndocs/context.md-7- b3\ndocs/context.md-8- b4\ndocs/context.md:9: birch\ndocs/context.md-10- c1' grep birch --context 2
gives "--size" 0 '6\tsrc/deep/tree.rs' files tree.rs --size
check "--mtime is a local date and time" '"$BIN" files tree.rs --mtime | grep -qE "^$(date +%Y)-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}	src/deep/tree.rs$"'
gives "grep --json" 0 '[{"path":"Cargo.toml","line":2,"text":"name = \\"alder\\""}]' grep alder Cargo.toml --json
gives "grep --json --count" 0 '[{"path":"docs/many.txt","count":201}]' grep juniper --json --count
gives "grep --json with nothing found" 1 '[]' grep nothing-at-all --json
gives "files --json --size" 0 '[{"path":"src/deep/tree.rs","size":6}]' files tree.rs --json --size
# An escape sequence, a bell and the 8-bit escape in a line.
gives "control characters in a line do not come through" 0 \
  'docs/escape.txt:1: fir \0357\0277\0275]0;title\0357\0277\0275 \0357\0277\02752J end' grep fir docs/escape.txt
gives "nor in JSON" 0 \
  '[{"path":"docs/escape.txt","line":1,"text":"fir \\u001b]0;title\\u0007 \\u009b2J end"}]' grep fir docs/escape.txt --json
name=$(printf 'name\302\2332J.txt')
echo 'spruce' >"$name"
gives "nor in a file name" 0 'name\0357\0277\02752J.txt:1: spruce' grep spruce --all
gives "nor from files" 0 'name\0357\0277\02752J.txt' files 'name*' --all

# One text file over 64 MB.
mkdir "$TMP/large" && cd "$TMP/large" || exit 2
{ echo willow; yes 'a line of text that fills the file' | head -c 67200000; } >large.txt
echo willow >small.txt
gives "a text file over 64 MB is left out of a folder" 0 'small.txt:1: willow' grep willow
says "and named" '1 over 64 MB, searched only when named: large.txt'
gives "and read when it is named" 0 'large.txt:1: willow' grep willow large.txt
gives "even next to its folder" 0 'large.txt:1: willow\nsmall.txt:1: willow' grep willow . large.txt

# --- the doctor's list ---------------------------------------------------------------------------
tracked() {
  printf '{"vault": "%s", "devRoot": "%s"}\n' "$(native "$1")" "$(native "$TMP")" >"$KNOWLEDGE_HOME/config.json"
  "$BIN" doctor --only tracked --pretty 2>&1
}
check "the doctor finds the index reader and git agree" 'tracked "$R" | grep -q "PASS  tracked"'
# Git is pointed at another index, so the two lists differ.
cp "$R/.git/index" "$TMP/other" && echo new >"$R/new.txt" && GIT_INDEX_FILE="$(native "$TMP/other")" g -C "$R" add new.txt
check "and fails when they do not" 'GIT_INDEX_FILE="$(native "$TMP/other")" tracked "$R" | grep -q "FAIL  tracked"'

cd / && rm -rf "$TMP"
echo
echo "$fails failed"
[ "$fails" -eq 0 ]
