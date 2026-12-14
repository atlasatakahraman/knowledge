## Tooling

Knowledge work goes through `knowledge`: it costs fewer tokens and reaches more.

- **If `knowledge` has an equivalent, use it.**

| Instead of | Use | When |
|---|---|---|
| Bash + Read | `<cmd> \| knowledge keep "<label>" --q "<q>"` | Output over ~2,000 chars to filter or search. `keep` prints 2,000 chars at most, so anything shorter is cheaper read whole |
| WebFetch | `knowledge fetch <url> --q "<q>"` | Any web page: Markdown back, private addresses refused |
| Re-reading a vault note | `knowledge find "<q>"`, from any folder | It's in the vault index |
| Re-reading a repo doc, or a kept/fetched output | `knowledge find "<q>" --repo [<name>]` / `--captures` | It's indexed (captures: 14 days) |
| Reading notes to see how they connect | `knowledge graph <note> [<note>]` | A note's links in and out, or the path between two |
| Grep or Read across a checkout for a symbol | `knowledge find <symbol> --code` / `knowledge graph <symbol> [<symbol>] --code` | Where it is defined, what uses it and what it uses, or the path between two |
| `grep -r`, `find` across a folder | `knowledge grep <regex> [path]` / `knowledge files <glob> [path]` | Text or file names in a checkout: tracked files only (`--all` for the rest), so no build output |
| `du`, `wc -l`, a timing loop | `knowledge size [path]` / `knowledge time -- <command>` | Bytes, files and lines; a command's real time, without the shell's own |
| — | `WebSearch`, used **directly** | Finding URLs: titles + URLs + a short synthesis, not pages |

**Web pattern:** `WebSearch` to find → `knowledge fetch` to read → `knowledge find --captures` to
re-query. Nothing blocks `WebFetch`: this rule is what keeps it out.

- **No default tool without a reason that can be named.** `Read`, `Grep`, `Glob`, `Bash` and
  `WebFetch` are the exception: the exact bytes for an `Edit`, a file under the ~4 KB break-even
  that a retrieval tier already named, an image, short fixed output, or mutating state.
  Convenience is not a reason. Recon is `knowledge find --code` / `graph --code` for the code and
  `knowledge keep` / `find` for the reads.
- **Bash is the agent's shell, where the harness has it.** On Windows, PowerShell is for
  Windows-native work only: the registry, services, CIM, junctions. A failing program does not stop
  a PowerShell script, so check `$LASTEXITCODE`. A recursive search is `knowledge grep`, where "or"
  is a bare `|`; `grep` on a named file or a pipe is fine.
- **All file writes use native `Write` / `Edit`.** Before an `Edit` or `Write` of an existing file,
  read it with the native `Read` tool in this session, the lines to change (offset and limit) at
  least. A `cat`, `sed -n` or `grep` through a shell does not count.
- **The repos' code goes through the code map.** `knowledge find <symbol> --code` says where a
  symbol is defined, `knowledge graph <symbol> [<other>] --code` what uses it and how two connect:
  one SQLite file per checkout, brought level before every answer, zero tokens.
- **A library's docs are read before its code is written,** for the version installed: through a
  documentation server such as Context7 where one is connected, else the official page with
  `knowledge fetch`. A live test on the installed version outranks both. No query carries personal
  data.
- **Retrieval health, zero tokens:** `knowledge doctor --pretty` asserts the vault index is
  complete and the questions in `retrieval-cases.json` return the right note.
