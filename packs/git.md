## Git

- **Nothing is committed until I give an explicit go, and each push needs its own yes.** While I
  am still deciding how something should work, leave changes uncommitted. In the vault, run
  `git log` first: the background compile may already have committed the files. Before a push, run
  `git fetch` and `git log origin/<branch>..<branch>`: a push sends every unpushed commit. Ask,
  then wait.
- **Commit by area, each commit building on its own, the vault in its own commit.** Never a
  non-compiling intermediate commit. Every commit has a body that says why: the vault records the
  body as the commit's reason, so a subject-only commit leaves an empty record. Stage only the
  named paths, never a whole folder.
- **Gate before every commit: types, lint, build, secret scan — all four, every time.** Errors
  already there are fixed too, in their own commit, so the change's diff stays its own; new ones
  from the change block it.
