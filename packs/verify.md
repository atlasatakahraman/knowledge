## Verification

- **Verification tasks are comprehensive by default**, not spot checks: "verify X" means the whole
  set against the live thing, not a sample.
- **Clean startup matters** — no plugin or tool loading errors. Catch duplicate keymaps or
  malformed specs early rather than letting them surface as runtime noise.
- **Before marking UI work done, click through every interaction in a real browser and read the
  console** — not just the golden path, and runtime, hydration and CSP errors, not just visual
  layout.
- **Verify across every context before marking complete** — a control gets checked on every ground
  it can land on and in every state (resting, hover, focus), with the worst case written down.
- **Idle machine for latency timing.** CPU-heavy work (builds, lint) waits until a timing run
  finishes.
- **A fact nobody confirmed is marked PLACEHOLDER.** A name, date, price or number that was guessed,
  or came from an AI-written draft, carries the mark in the file and is listed for me before
  handover.
- **Comparing configs across platforms — check file counts and sizes first** to scope the diff,
  before reading files.
