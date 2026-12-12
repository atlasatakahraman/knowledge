#!/usr/bin/env bash
# The speed and memory bars of `knowledge grep` and `knowledge files` (agent shell plan, Stage 1).
# Run by hand on an idle desktop: CI has no rg, no fd and no second checkout.
#   bash checks/verbs-bench.sh target/release/knowledge [<a larger checkout>] [<the installed build>]
# Each time is the best of 9 after one warm-up. Windows starts an exe in half the time while a copy
# of it runs, and the installed build always has an MCP server running, so one instance of each
# build is held open for the whole run.
set -u
BIN=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
ROOT=$(cd "$(dirname "$0")/.." && pwd)
BIG=${2:-}
OLD=${3:-}
fails=0
for tool in rg fd; do command -v "$tool" >/dev/null || { echo "needs $tool on PATH"; exit 2; }; done

# A server ends when its input closes, which the end of this script does.
exec {held}> >("$BIN" mcp >/dev/null 2>&1)
[ -z "$OLD" ] || exec {held_old}> >("$OLD" mcp >/dev/null 2>&1)

# best <command...>: the best of 9 wall times, in tenths of a millisecond. EPOCHREALTIME is bash's
# own, so no `date` is spawned inside what is timed. Only stdout goes to /dev/null: rg and fd find
# out that nobody reads it and stop early otherwise, so it is a file.
OUT=$(mktemp)
best() {
  "$@" </dev/null >"$OUT" 2>/dev/null
  local s e t low=999999999
  for _ in 1 2 3 4 5 6 7 8 9; do
    s=$EPOCHREALTIME
    "$@" </dev/null >"$OUT" 2>/dev/null
    e=$EPOCHREALTIME
    t=$(((${e/[.,]/} - ${s/[.,]/}) / 100))
    [ "$t" -lt "$low" ] && low=$t
  done
  echo "$low"
}
ms() { printf '%d.%d' $(($1 / 10)) $(($1 % 10)); }
# bar <label> <time> <limit>
bar() {
  local word=PASS
  [ "$2" -le "$3" ] || { word=FAIL; fails=$((fails + 1)); }
  echo "$word  $1: $(ms "$2") ms, limit $(ms "$3")"
}

cd "$ROOT" || exit 2
start=$(best "$BIN" --version)
echo "      knowledge --version: $(ms "$start") ms"
for p in 'fn main' '\bfault\w*' 'let '; do
  bar "grep '$p', this checkout (rg $(ms "$(best rg -n "$p" .)"))" "$(best "$BIN" grep "$p" .)" 1250
done
bar "grep 'fn main' src" "$(best "$BIN" grep 'fn main' src)" $((start + 150))
fd=$(best fd -e rs . .)
bar "files '*.rs' (fd $(ms "$fd"))" "$(best "$BIN" files '*.rs' .)" $((fd * 11 / 10))

if [ -n "$BIG" ]; then
  cd "$BIG" || exit 2
  for p in 'useState' 'import .* from' 'classname'; do
    rg=$(best rg -n "$p" .)
    bar "grep '$p', $(basename "$BIG") (rg $(ms "$rg"))" "$(best "$BIN" grep "$p" .)" $((rg * 11 / 10))
  done
  fd=$(best fd -e tsx . .)
  bar "files '*.tsx', $(basename "$BIG") (fd $(ms "$fd"))" "$(best "$BIN" files '*.tsx' .)" $((fd * 11 / 10))
  # Every line of every file matches: what is kept must not grow with what is found. The last line of
  # stderr says how many matches were left out, so a run that stopped early shows.
  if command -v powershell.exe >/dev/null; then
    peak=$(powershell.exe -NoProfile -Command "
      \$p = Start-Process -FilePath '$(cygpath -w "$BIN")' -ArgumentList 'grep . --all' \
        -NoNewWindow -PassThru -RedirectStandardOutput '$(cygpath -w "$OUT")' -RedirectStandardError '$(cygpath -w "$OUT.err")'
      \$h = \$p.Handle; \$top = 0
      while (-not \$p.HasExited) { \$p.Refresh(); \$top = [Math]::Max(\$top, \$p.PeakWorkingSet64); Start-Sleep -Milliseconds 50 }
      [int](\$top / 1MB)" | tr -d '\r')
  else
    peak=$(($(/usr/bin/time -o "$OUT.peak" -f %M "$BIN" grep . --all >/dev/null 2>"$OUT.err"; cat "$OUT.peak") / 1024))
  fi
  word=PASS
  [ "$peak" -le 300 ] || { word=FAIL; fails=$((fails + 1)); }
  echo "$word  grep . --all, $(basename "$BIG"): peak $peak MB, limit 300 ($(grep more "$OUT.err"))"
fi

# The guard runs before every tool call, so a larger binary must not slow its start.
if [ -n "$OLD" ]; then
  call='{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git status"},"cwd":"."}'
  echo "$call" >"$OUT.call"
  # guard <binary>: one run, in microseconds.
  guard() {
    local s=$EPOCHREALTIME e
    "$1" hook pre-tool --harness claude <"$OUT.call" >/dev/null 2>&1
    e=$EPOCHREALTIME
    echo $((${e/[.,]/} - ${s/[.,]/}))
  }
  cd "$ROOT" || exit 2
  # Turn by turn, so that a change in the machine's load reaches both.
  for _ in $(seq 101); do
    guard "$OLD" >>"$OUT.old"
    guard "$BIN" >>"$OUT.new"
  done
  old=$(sort -n "$OUT.old" | sed -n 51p) new=$(sort -n "$OUT.new" | sed -n 51p)
  bar "the guard's median (installed $(ms $((old / 100))))" $((new / 100)) $((old / 100 + 10))
fi
rm -f "$OUT" "$OUT".*
echo "$fails failed"
[ "$fails" -eq 0 ]
