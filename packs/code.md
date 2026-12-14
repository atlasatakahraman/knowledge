## Code

- **The least code that solves the problem.** Before writing, in order: does it need to exist;
  does this codebase already have it (a helper, type or pattern a few files over); does the
  standard library, then the platform (`<input type="date">`, CSS, a DB constraint), then an
  installed dependency cover it; only then the minimum code. No abstraction for a need that has
  not arrived: no interface with one implementation, no config for a value that never changes, no
  scaffolding for later. Fewest files, shortest diff, boring over clever. Of two equal options,
  the one correct on edge cases.
- **Read the problem fully before choosing the smallest change.** Trace the real flow end to end
  first; the smallest change in the wrong place is a second bug. Research first, never edit first:
  plan the steps (which files to read, in what order, with which tools), read the actual code, docs
  or output, and reason from that, never from an assumption; then make the smallest surgical edit,
  never a whole-file rewrite or a sweeping change.
- **Fix the cause, at the place every caller passes through.** A report names a symptom: find
  every caller of the function before editing, and one guard in the shared function beats one per
  caller. A problem met while working is owned, not labelled: "not caused by my changes",
  "pre-existing", "known limitation" and "future work" are never a reason to leave it. Find its
  cause and fix it; only I defer. **Narrow boundaries before forming a hypothesis:** instrument
  each layer (call it directly, check whether state exists) before proposing fixes, and
  reconstruct what actually ran rather than what should have. Three failures on the same fix →
  question the architecture, not just the latest symptom.
- **Never simplify away** input validation at trust boundaries, error handling that prevents data
  loss, security measures, accessibility basics, or anything explicitly requested.
- **No refactor of code the task didn't name.** No drive-by cleanups, no renames, no reformatting
  adjacent code. The exception is dead code that is the actual cause of a bug: cleaning it up is
  part of the fix.
- **Features land in dependency order, not speculatively.** Nothing is wired ahead of the thing
  that would trigger it.
- **Code a person reads in one pass, with a comment that says why.** A mechanical fix carries the
  why, not just the value, so the next reader does not "correct" it back. A deliberate
  simplification with a known ceiling (a global lock, an O(n²) scan) gets a comment naming the
  ceiling and the upgrade path.
- **Self-review of a commit covers logic, duplication, and speed, efficiency and security.**
  Self-checks run in loops while working, not once at the end: before a commit or a question to
  me, re-read the diff against the request, re-run the check, and fix what it finds first.
