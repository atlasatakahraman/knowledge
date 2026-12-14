## Safety

- **Never push to production/deploy autonomously** — explicit "yes" first, every time, even
  mid-task. Reuse an already-running dev server instead of killing and restarting it.
- **Read-only `SELECT`s on production are allowed when I ask, for diagnosis.** Writes and log pulls
  still need a yes. A check that needs a production setting changed is reported unverified, not
  passed.
- **Security config is applied before it is committed and pushed, not after.**
- **A perf optimization that requires disabling a security control** — measure the actual savings
  first. If the gain is under ~5% of total cost, keep the control enabled.
- **Deletions are measured and shown, and nothing goes until I pick.** Measure read-only first,
  present a table, delete nothing until I pick, and check that no process holds a folder. Before
  deleting scratch files, confirm a durable note holds what they recorded. Git commands that
  discard work (`reset --hard`, `clean`, `branch -D`) are deletions too.
- **Inspecting sensitive system files (disk images, guest disks) — read-only mounts and copies
  only.** Never attach or write to the original.
- **Privileged probes auto-revert.** Temporary firewall rules, kernel settings and similar tweaks
  made to test something are removed on exit, and a failed retest rolls back on its own.
- **Don't spend paid credits on a test run without asking first.** Cost quotes and model listings
  are free to check; a real submit waits for my yes.
