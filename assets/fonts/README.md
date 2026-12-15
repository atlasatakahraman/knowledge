# The website's fonts

The faces `assets/site.ts` serves with the website, each from its family's own release, unmodified:
no subsetting, no conversion, no renaming. Each family is under the SIL Open Font License 1.1, whose
text ships beside its files as `OFL.txt`. The rest of this repository is MIT; these files are not.

| File | Source | Version | Bytes | SHA-256 |
|---|---|---|---|---|
| `newsreader/Newsreader[opsz,wght].woff2` | [productiontype/Newsreader](https://github.com/productiontype/Newsreader) at `cfcb4f7af0e52c25e8df2a2431814c8e5fe2e155`, `fonts/variable/woff2/` | 1.003 | 214,880 | `1faa3380ac0e87e057b180e03fd94bd708a612afb67d2590677be4508909fae9` |
| `newsreader/OFL.txt` | same commit, root | | 4,394 | `fdfad38143ec470553cae82a1e45320bdd1b9ec70415d37bd0171051d8a4ded8` |
| `hanken-grotesk/HankenGrotesk[wght].woff2` | [marcologous/hanken-grotesk](https://github.com/marcologous/hanken-grotesk) at `eff37d18946b018ad239cf5fd3992db5d19b82a0`, `fonts/webfonts/` | 3.014 | 62,244 | `170db667e22d3d138440de92431b2a4c7695ad06bef89354e59b25b4114dd7eb` |
| `hanken-grotesk/HankenGrotesk-Italic[wght].woff2` | same commit, same folder | 3.014 | 63,560 | `69bef5a645d888d5e22ac58989280a5634283e8538e841d79d5b4560d637b318` |
| `hanken-grotesk/OFL.txt` | same commit, root | | 4,402 | `e02ccb89a86839b22feff7872ff5cc355cc0f58318d29eee20e2cf83a612f16d` |
| `jetbrains-mono/JetBrainsMono-Regular.woff2` | [JetBrains/JetBrainsMono](https://github.com/JetBrains/JetBrainsMono) release `v2.304`, `JetBrainsMono-2.304.zip` → `fonts/webfonts/` | 2.304 | 92,164 | `a9cb1cd82332b23a47e3a1239d25d13c86d16c4220695e34b243effa999f45f2` |
| `jetbrains-mono/OFL.txt` | same zip, root | | 4,399 | `30f0c136e3c88e422d0791acd97238870f9054a9729bc34cf2ff0d4ed8cac4ad` |

Newsreader and Hanken Grotesk publish no releases, so their files come from a pinned commit; each
file's git blob hash matched that commit's tree. JetBrains Mono's zip has SHA-256
`6f6376c6ed2960ea8a963cd7387ec9d76e3f629125bc33d1fdcd7eb7012f7bbf`, and the two files taken from it
matched tag `v2.304`'s tree. Only the faces the pages use are here: upright Newsreader for headings,
Hanken Grotesk upright and italic for the text, JetBrains Mono Regular for code.

To move a family to a newer release, replace its files from the same source, update this table, and
run `bun --bun assets/site.ts && bun --bun assets/site.ts --check`.
