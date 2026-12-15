# Benchmark

What the README's numbers are, how each was measured, and how to rerun the ones that can be.

## Tokens to an answer

How much an agent reads to reach the answer to a question: with `knowledge find`, against grep
and the Read tool. **83% fewer tokens overall** on the run below.

| | Found | knowledge | grep + Read | Fewer |
|---|---|---|---|---|
| Notes, 33 questions | 33/33 | ~114,417 tokens | ~584,561 | **80%** (49% against the best single-word grep) |
| Code, 20 symbols | 20/20 | ~2,867 | ~126,234 | **98%** |
| All | | ~117,283 | ~710,795 | **83%** |

`knowledge find` took ~35.2 ms per question (mean of the per-question medians), `find --code`
~68.2 ms, and `find --code` with `graph --code` ~136.8 ms. Windows 10, Ryzen 5 5500, release
build of 0.14.1, 2026-12-15.

### Rerun it

```bash
cargo build --release --locked
bun --bun bench/tokens.ts target/release/knowledge
```

It prints one row per question and the three summary lines above, and removes its temp folder.

### The fixture

The number is public because the fixture is this repository: `template/` as the vault, with
`docs/*.md`, `README.md` (as `Overview.md`) and `AGENTS.md` (as `Agent-Install.md`) added under
`20-Knowledge/knowledge/`; and a clone of its `HEAD` as the checkout. Both sit in a temp folder with
their own `KNOWLEDGE_HOME` and an empty `HOME`, so the binary sees nothing else. The fixture copies
the working tree, so the numbers move a little with the docs; a run is pinned by its commit.

The questions are in [`bench/questions.json`](../bench/questions.json): 33 questions a user asks
about notes, each naming the note that answers it, and 20 symbols, each naming the file that
defines it. The symbols were picked by a rule, not by hand: each `fn` defined once in `src/`, with a
name of 6 or more characters and at least 3 uses across at least 2 files; the first 20 by the SHA-1
of the name.

### The method

Characters are counted, the way the agent's context receives them; tokens are estimated at 4
characters each. The percentages are ratios of characters, so they do not depend on that estimate.

- **knowledge, notes:** `find`'s output, then one whole Read of the note it names. A question whose
  note `find` does not list pays `find`'s output and then grep's whole cost on top.
- **grep, notes, two baselines.** Realistic: grep for every word of the question (stopwords and
  words under 3 letters dropped), rank the files by how many of the words they hold, then by total
  matches, and Read whole files in that order until the answer's note is read. Best case: the one
  word of the question that reaches the note for the least, an oracle no agent has, which only errs
  in grep's favour.
- **knowledge, code:** `find <symbol> --code` and `graph <symbol> --code`, both outputs.
- **grep, code:** `git grep -n -w` over `*.rs *.ts *.mjs *.js *.sh`, then a Read of 40 lines above
  and 5 below each use (where the enclosing function starts), merged per file. The definition's own
  line needs no Read.
- **Reads** are counted as the Read tool returns them: `cat -n` format, a 6-wide line number and a
  tab, at most 2,000 lines.
- **Latency** is the median of 5 runs per question, then the mean across questions, measured from
  process start to exit.

## The hooks

| | Measured | Budget |
|---|---|---|
| Prompt hook (`hook prompt`), in process | 9.1 / 8.7 / 6.8 ms over three prompts | 20 ms |
| Guard (`hook pre-tool` on `npm i`, a matched deny), in process | 3.0 ms | 30 ms |

The README's pills quote the slowest of each, median of 21 runs, on the maintainer's own vault at
2,865 notes. On that vault 0.14.0 took 21.0 / 20.1 / 13.4 ms, over its budget, because its query
grows with the vault. 0.14.1 changed two things. The query ranks through FTS5's `rank` column, so
SQLite builds a snippet only for the rows it returns, not for every match. And every reader opens
the index read-only, which skips the read-write setup and makes the close cheap. The answers did
not change: 1,695 prompts, 36 `find` questions and 50 `find --captures` queries gave 0.14.0's
output byte for byte. The guard opens no index, so no line on its path changed, and its number is
0.14.0's.

Over the 1,138 prompts the maintainer typed, one run each, the median is 10.0 ms and p95 19.9 ms
(0.14.0: 23.3 and 36.6). 54 of them (4.7%) still take over 20 ms, the slowest 37.5 ms: prompts
with many words that are common in the vault. That tail is measured, not worked, and is measured
again as the vault grows. The vault and the prompts are private, so the method is public and the
inputs are not. Windows 10, Ryzen 5 5500, 2026-12-15.

Both hooks are timed in process, from the hook's start to its answer, because the process start
around them belongs to the OS, not the hook. Wall times were 37.1–39.3 ms for the prompt hook and
33.4 ms for the guard, beside a floor of 30.4 ms for a bare `knowledge --version`. That floor
depends on where the binary sits: on this machine the same bytes start in 9.8 ms from the folder
`cargo install` put them in (the guard then takes 12.7 ms wall) and in about 30 ms as a copy in any
other folder, and 300 launches of a copy do not close the gap. So builds are compared as fresh
copies side by side: this build ran 7.0 to 12.6 ms faster than 0.14.0 on the prompt hook, and
within 0.2 ms of it on the guard and the floor.

## The code map against graphify

Before the code map, a graphify index answered symbol questions. On the same 20 symbol questions
in the maintainer's checkouts, the code map found 20 to graphify's 15, at a mean of 244 ms to its
1,481 ms, which is why it replaced graphify. The fixture run above measures the code map alone.
