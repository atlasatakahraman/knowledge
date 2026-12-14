## Bun

- **bun, never npm, pnpm, yarn or npx.** `bun install`, `bun add`, `bun run`, and one lockfile,
  `bun.lock`. A repository that already runs on another manager is the exception: use that one there,
  and ask before switching it. A second lockfile beside `bun.lock` is a mistake: tell me, then
  remove it and ignore it.
- **Scripts run on bun too: `bun --bun <command>`.** When a tool breaks under it, run that one on
  node and write down why in the repository's docs, so nobody finds it out twice.
- **`bunx --bun <package>`, never bare `bunx`.** Without the flag, a package that asks for node gets
  node, which then fails on bun's temporary install. The error names a missing package and looks
  like a broken release; a `Node.js v…` line at its end is the sign.
- **Check for a bun-only or node-only module before using it.** SQLite is `bun:sqlite` here.
