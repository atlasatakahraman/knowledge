<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/banner-dark.svg">
    <img alt="knowledge" src="../assets/banner-light.svg" width="880">
  </picture>
</p>

<p align="center">
  <a href="../README.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-dark.svg"><img alt="Read in English" src="../assets/badges/lang-light.svg" height="34"></picture></a>
  <a href="README.tr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-tr-dark.svg"><img alt="Türkçe oku" src="../assets/badges/lang-tr-light.svg" height="34"></picture></a>
  <a href="README.es.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-es-dark.svg"><img alt="Leer en español" src="../assets/badges/lang-es-light.svg" height="34"></picture></a>
  <a href="README.pt.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-pt-dark.svg"><img alt="Ler em português" src="../assets/badges/lang-pt-light.svg" height="34"></picture></a>
  <picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/here-fr-dark.svg"><img alt="Français" src="../assets/badges/here-fr-light.svg" height="34"></picture>
  <a href="README.de.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-de-dark.svg"><img alt="Auf Deutsch lesen" src="../assets/badges/lang-de-light.svg" height="34"></picture></a>
</p>

<p align="center">
  <a href="https://github.com/atlasatakahraman/knowledge/stargazers"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-fr-dark.svg"><img alt="étoiles" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-fr-light.svg" height="28"></picture></a>
  <a href="https://github.com/atlasatakahraman/knowledge/tags"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-fr-dark.svg"><img alt="dernière version" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-fr-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="#compatible-avec"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/harnesses-fr-dark.svg"><img alt="agents : Claude Code, Codex, OpenCode, App Claude" src="../assets/badges/harnesses-fr-light.svg" height="28"></picture></a>
  <a href="#compatible-avec"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/platforms-fr-dark.svg"><img alt="plateformes : Windows, Arch" src="../assets/badges/platforms-fr-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/prompt-hook-fr-dark.svg"><img alt="prompt hook : ~21,0 ms" src="../assets/badges/prompt-hook-fr-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/guard-fr-dark.svg"><img alt="guard : ~3,0 ms" src="../assets/badges/guard-fr-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/tokens-fr-dark.svg"><img alt="tokens : 83 % de moins que grep" src="../assets/badges/tokens-fr-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/find-fr-dark.svg"><img alt="knowledge find : 33/33, ~40 ms" src="../assets/badges/find-fr-light.svg" height="28"></picture></a>
</p>

<p align="center"><b>Un savoir qui grandit avec vous et vos agents.</b><br>
Mémoire et règles pour les agents de code. Qui vous êtes, ce que vous avez exclu et
ce que vous avez décidé, chargés dans chaque session de chaque agent que vous utilisez.</p>

<picture>
  <source media="(max-width: 1011px) and (prefers-color-scheme: dark)" srcset="../assets/hero-fr-phone-dark.svg">
  <source media="(max-width: 1011px)" srcset="../assets/hero-fr-phone-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-fr-dark.svg">
  <img alt="Les agents vous oublient. Qui vous êtes et votre façon de travailler se chargent d’abord, en entier, à chaque session. Ils ignorent vos règles. Un guard sur chaque appel d’outil refuse ce que vous avez exclu : git push attend votre oui. Personne ne note rien. Les sessions, les commits et les décisions s’enregistrent d’eux-mêmes. Chaque outil garde sa propre mémoire. Claude Code, Codex, OpenCode et l’app Claude partagent une seule mémoire, qui grandit à chaque session." src="../assets/hero-fr-light.svg">
</picture>

## Ce que vous y gagnez

- **Un agent qui vous connaît.** Qui vous êtes et comment vous travaillez est chargé en entier au début de
  chaque session, quel que soit le projet.
- **Des règles qui tiennent.** Vous les choisissez une fois, en langage courant. Un guard examine chaque
  appel d’outil : un push, un nouveau paquet ou un `git reset --hard` attendent votre accord.
- **Un journal que personne n’a à écrire.** Chaque session laisse la note du jour, une note par commit avec
  sa raison, et les décisions que vous avez prises.
- **Des réponses, pas des recherches.** Les notes utiles à votre prompt sont là avant que l’agent ait lu un
  mot. Pour le reste, un seul appel à `knowledge find` suffit.
- **Une seule mémoire pour tous vos outils.** Ce que Claude Code a appris, Codex et OpenCode le savent
  aussi.

Le tout est du simple Markdown dans un dossier à vous, le *vault*, avec son propre dépôt git.

## Une session, concrètement

Les sorties sont réelles, avec la documentation de ce dépôt comme vault. Les chemins sont raccourcis et les
longues réponses coupées.

**Vous tapez un prompt.** Les notes qui y répondent sont là avant que l’agent ait lu un mot :

```text
> update knowledge to the newest release

Relevant notes from the knowledge vault (~/knowledge):
- **update** — Test versions (`v0.14.0-rc.1`) are marked as pre-releases, and GitHub never calls one …
- **verify** — …or update.md over an older version. How a release is made and signed: release.md …
- **install** — Then: update.md to update, remove.md to take it out, security.md for signing …
```

**L’agent cherche quelque chose.** Il le trouve en un seul appel, depuis n’importe quel dossier, au lieu
d’un grep suivi d’une pile de fichiers à lire :

```text
$ knowledge find "check the signature on a downloaded release"
release — ~/knowledge/20-Knowledge/knowledge/release.md
  …6. Check the signature…
install — ~/knowledge/20-Knowledge/knowledge/install.md
  Each release has one archive per platform, `SHA256SUMS` over them, the maintainer's signature …
verify — ~/knowledge/20-Knowledge/knowledge/verify.md
  …Three checks, each answering a different question: | Check | Answers | Trusts | …
```

**L’agent tente quelque chose que vous vouliez valider.** Le guard répond avant que la commande ne
s’exécute :

```text
$ npm install zod
ask: dependency-add (never-add-a-dependency-without-asking-first): a new dependency waits for the
owner's yes, after a compared question (Hard-Rules § Dependencies and licensing)
```

**La session se termine.** La note du jour, les commits et les décisions sont écrits dans le vault, puis
poussés vers votre propre dépôt distant s’il en a un.

## Installation

Collez ceci dans Claude Code, Codex ou OpenCode :

```text
Installe knowledge pour moi depuis https://github.com/atlasatakahraman/knowledge.
Suis son AGENTS.md : apprends d'abord à me connaître, puis demande-moi une seule fois avant de modifier quoi que ce soit.
```

1. **Il fait d’abord connaissance.** Ce que vous développez et ce que vous apprenez, comment vous aimez les
   réponses, où va le travail terminé, quand vous voulez des tests, quelles règles vous intéressent. Dix
   questions au plus, chacune avec une suggestion, et vous pouvez passer celles que vous voulez. À ce
   stade, il ne fait que regarder : rien n’est modifié.
2. **Il demande ensuite une seule fois.** Un court résumé dit ce qui sera téléchargé, quels dossiers et
   réglages changent, ce qu’il écrira sur vous et quelles règles seront ajoutées. Un seul oui couvre tout.
3. **Puis il fait le travail.** Il contrôle la signature, la somme de contrôle et l’attestation de build de
   la version avant de décompresser quoi que ce soit, installe `git`, `gitleaks` et `gh` s’ils manquent,
   prépare le vault et finit par une vérification complète. Il ne s’arrête que si un contrôle échoue ou
   s’il tombe sur quelque chose que le résumé ne disait pas.

Sur un Windows 11 tout neuf, cela a pris de 8 à 12 minutes, dont environ 4 de téléchargement. Les demandes
d’autorisation de votre agent s’affichent toujours, et il ne faut se connecter à GitHub que si vous voulez
y garder une copie privée de votre vault. Vous préférez le faire vous-même ? Les étapes sont dans
[Installation à la main](#installation-à-la-main).

## Compatible avec

| | Mémoire et règles | Quand une règle est en jeu |
|---|---|---|
| **Claude Code** | À chaque session | Le guard vous demande, ou refuse |
| **Codex** | À chaque session | Le guard refuse, car Codex ne peut pas poser la question |
| **OpenCode** | À chaque session | Le guard refuse |
| **App Claude** | Trouve, lit et écrit des notes dans une conversation | Pas de guard : la conversation n’exécute aucune commande |

Des versions existent pour Windows, macOS et Linux, chacune en x64 et en ARM. L’essai complet, de bout en
bout, a été fait sous Windows et Arch Linux. Plus de précisions dans
[Les outils en détail](#les-outils-en-détail).

## Vos données et le réseau

- **Le vault est du simple Markdown dans votre propre dépôt git.** En dehors de lui, il n’y a que les index
  propres à chaque machine, à côté de votre configuration, reconstruits à partir des notes en une seconde
  environ.
- **Pas de télémétrie.** Aucun hook ne contacte un serveur à nous, et rien ne cherche de mise à jour de
  lui-même.
- **Ce qui passe par le réseau :** `git pull` et l’envoi des journaux, vers le dépôt distant de votre
  vault ; `fetch`, quand vous ou l’agent le lancez ; `update --plan`, quand vous le lancez ; et les notes
  rédigées après une session, avec la CLI et le compte de votre propre agent.
- **Ce qui n’est jamais lu :** les identifiants de vos agents. knowledge lance la CLI de l’agent et la
  laisse se connecter elle-même.

La liste complète, et les adresses que `fetch` refuse : [docs/security.md](../docs/security.md).

## Les commandes de tous les jours

Le plus souvent, c’est votre agent qui les lance. Ces six-là méritent d’être connues :

| Commande | À quoi elle sert |
|---|---|
| `knowledge find "<question>"` | Qu’est-ce que j’ai écrit ou décidé à ce sujet ? |
| `knowledge graph <note> <note>` | Quel est le lien entre ces deux notes ? |
| `knowledge doctor --pretty` | Tout fonctionne ? Le premier réflexe quand quelque chose paraît bizarre |
| `knowledge update --plan` | Y a-t-il une nouvelle version, et comment l’installer ? |
| `/knowledge new <kind>` | Dans une session : écrit une note, une décision ou un plan dans le vault |
| `/knowledge-interview` | Dans une session : pose des questions pour mieux cerner qui vous êtes et vos règles |

## À votre façon

L’installation vous laisse un petit vault qui vous connaît déjà et qui grandit à chaque session.

### Votre première session dans un nouveau vault

- **Dites-en plus sur vous.** `/knowledge-interview` pose des questions, un sujet à la fois, sur ce qui est
  encore vide. Ou bien ouvrez `00-Meta/Identity.md` et écrivez.
- **Changez vos règles.** Modifiez `00-Meta/Hard-Rules.md`, puis lancez `knowledge rules lock`.
  `knowledge rules packs` montre les groupes de règles que vous pouvez encore ajouter.
- **Notez les questions auxquelles le vault doit toujours savoir répondre,** dans
  `00-Meta/retrieval-cases.json`. `knowledge doctor` les pose à chaque fois : vous savez donc tout de suite
  quand une note devient introuvable.
- **Ouvrez le vault dans Obsidian si le cœur vous en dit.** Les notes y deviennent des pages reliées, avec
  un graphe. Rien ici n’en a besoin.

## Comment ça marche

Un seul binaire natif, `knowledge`, répond à tous les hooks. Aucun ne démarre de runtime JavaScript, et
l’index du vault tient dans un unique fichier SQLite par machine.

- **Au début de la session**, qui vous êtes et vos règles sont chargés en entier, le vault est mis à jour
  par un pull, et toute règle modifiée sans passer par `rules lock` est rétablie.
- **Chaque prompt** reçoit le nom des notes qui y répondent, avec leur meilleur passage (~21,0 ms).
- **Chaque appel d’outil** passe d’abord par le guard (~3,0 ms). Si une règle est en jeu, la réponse est
  `deny` ou `ask`, avec l’id de la règle.
- **À la fin de la session**, la note du jour, les notes de commit et les décisions sont écrites, et seuls
  ces journaux sont poussés.
- **À la demande :** `knowledge find` cherche dans les notes, la documentation des dépôts et les sorties
  conservées, et `knowledge graph` montre comment les notes sont reliées. `find --code` et `graph --code`
  disent où un symbole est défini et ce qui l’utilise. `keep` et `fetch` conservent les longues sorties et
  les pages web pour que vous puissiez y chercher plus tard.
- **`knowledge doctor`** vérifie tout d’un coup : l’index, les questions auxquelles le vault doit toujours
  savoir répondre, les liens, les journaux et les règles. S’il ne dit rien au début de la session, c’est
  que tout va bien.

Ce que chaque hook écrit, et quand : `template/00-Meta/Hook-Lifecycle.md`. Toutes les commandes, avec de
vraies sorties : [docs/verbs.md](../docs/verbs.md).

### Les règles et le guard

`00-Meta/Hard-Rules.md` reste une seule note, chargée en entier. Chaque section `##` est un groupe de
règles. Chaque règle est un point de liste qui commence par une ligne en gras, et c’est de cette ligne que
vient son id. Ce que le texte ne peut pas porter est dans `00-Meta/rules.lock` (JSON, suivi par git) : le
groupe de chaque règle, son type, les endroits où elle s’applique, le hash de son texte complet, et les
guards. Rien n’est ajouté au texte chargé. Après avoir modifié la note, lancez `knowledge rules lock` ou
laissez l’agent le faire : le guard vous demande d’abord.

- **Le guard** (`hook pre-tool`, sur l’événement qui précède chaque appel shell, édition ou MCP) découpe la
  ligne de shell en segments et en mots, puis répond `deny` ou `ask` avec l’id de la règle. Il ne lit que
  `rules.lock`. Quand il autorise, il n’affiche rien. Si le lock est absent ou abîmé, il autorise aussi,
  mais laisse une ligne sur stderr.
- **Le backstop**, le dernier rempart, est `githooks/pre-commit`. Il lance le hook du dépôt lui-même, puis
  gitleaks, puis `rules check --staged`, qui bloque un commit contenant un fichier interdit par un guard
  (comme `package-lock.json`) ou un Hard-Rules en désaccord avec le lock. `setup` l’installe dans le vault,
  dans le checkout de ce dépôt et dans chaque checkout cité par une page de `10-Repos`.
- **La restauration.** Au début de chaque session, `rules check --restore` est lancé. Si une règle diffère
  du lock alors que `HEAD` y correspond, elle reprend sa forme de `HEAD`, et une ligne le signale. Si
  `HEAD` n’y correspond pas non plus, le doctor affiche FAIL jusqu’à ce que vous lanciez `rules lock` ou
  annuliez la modification.

**Ce qu’il ne peut pas empêcher.** Un agent qui exécute du code sous votre compte peut modifier tout ce que
vous pouvez modifier. Le guard vous soumet les formes directes : un Edit, `sed -i`, une redirection,
`Set-Content`. Il ne peut pas juger une commande emballée dans autre chose (le `-e` d’un interpréteur, une
substitution, un échappement). Ces cas-là sont rattrapés après coup, par la restauration de la session
suivante et par le doctor.

## Pourquoi un fichier de mémoire ne suffit pas

Un fichier de mémoire marche jusqu’au jour où l’agent oublie de le lire, ou lit la copie d’un autre
dossier : la mémoire de Claude Code elle-même est séparée par répertoire de travail. Chaque outil garde la
sienne, si bien que ce que Codex a appris n’arrive jamais à Claude Code. Et une règle écrite dans un
fichier n’est qu’un conseil : rien n’arrête l’appel qui l’enfreint.

Ici, le hook s’exécute même si l’agent n’y pense pas. Vos règles sont chargées en entier à chaque session
de chaque outil, un guard fait respecter celles qu’une commande peut enfreindre, et ce sont les hooks qui
écrivent les journaux, pas la bonne volonté de l’agent. Un système de ce genre ne prévient pas quand il
tombe en panne, il se tait. Chaque partie a donc quelque chose qui la surveille :
`template/00-Meta/Why-This-Exists.md`.

## Les outils en détail

Dans la documentation, un outil de ce type s’appelle un *harness*. « Vérifié » veut dire essayé dans une
vraie session, sur une vraie installation : sous Windows (2026-11-23) et sous Arch (2026-11-25 ; Claude Code
et OpenCode, car Codex n’y est pas installé). En plus, le code qui relie chacun d’eux tourne en CI sur des
installations d’exemple.

| Outil | Ce qu’il reçoit | Ce qui fait respecter les règles | État |
|---|---|---|---|
| Claude Code | Identity et Hard-Rules en entier, importés dans `~/.claude/CLAUDE.md` ; les hooks du plugin sur neuf événements ; `/knowledge` ; la carte du code (`knowledge find --code`, `graph --code`) | Le guard sur `PreToolUse` (appels shell, édition et MCP), avec deny et ask ; la restauration au début de la session ; le backstop de pre-commit | Vérifié |
| Codex CLI | Le même texte, écrit en entier dans `~/.codex/AGENTS.md` ; les hooks du plugin sur huit événements, liés à la version du binaire ; `/knowledge` via `~/.agents/skills` ; `knowledge` par MCP, carte du code comprise | Le guard sur `PreToolUse` (`Bash`, `apply_patch`, appels MCP), deny seulement : une règle ask devient un deny, car Codex ne peut pas poser la question ; les hooks ne tournent qu’une fois que vous les avez examinés ; restauration et backstop | Vérifié |
| OpenCode | Le même texte, dans `~/.config/opencode/AGENTS.md` ; un plugin qui sert de pont sur huit événements, dont sept lancent le binaire ; `/knowledge` | Le guard dans `execute.before` (`shell`, `edit`, `write`, `patch`), deny seulement ; restauration et backstop | Vérifié ; ses événements de compactage et de suppression de session n’existent que dans l’app interactive et n’ont pas pu être essayés |
| App Claude, conversation | `knowledge mcp` : `find`, `graph`, `read`, et `note`, qui demande avant d’écrire | Rien : ni shell ni hooks, donc aucun appel à surveiller | Vérifié |
| Codex dans l’app ChatGPT | Les hooks du plugin Codex, une fois approuvés dans la CLI | Comme Codex ; les hooks pas encore approuvés sont ignorés sans avertissement | Prêt, non vérifié |
| Tout autre (`generic`) | Le même texte dans un fichier que vous indiquez, `knowledge find` et `graph`, et `knowledge note` pour écrire dans le vault | Rien pendant l’exécution : les règles ne sont que du texte. Le backstop de pre-commit tourne quand même dans chaque clone préparé par `setup` | Prêt, non vérifié |

Comment ajouter un outil : [docs/architecture.md](../docs/architecture.md#harnesses).

## Toutes les commandes

Toutes appartiennent à un seul binaire, `knowledge`. `knowledge <verb> --help` explique comment, quand et
pourquoi utiliser chacune d’elles, et n’exécute rien. Toutes les options, avec de vraies sorties :
[docs/verbs.md](../docs/verbs.md).

| Commande | Quand l’utiliser | Pourquoi |
|---|---|---|
| `find <query>` | vous voulez savoir ce que le vault dit d’un sujet et les MOC n’ont pas suffi ; `--captures`, `--repo` et `--code` cherchent dans les sorties conservées, la documentation des dépôts et les symboles | un seul appel donne la note et le bon passage, sans charger des fichiers entiers dans le contexte |
| `graph <note> [<note>]` | vous voulez savoir comment deux notes sont reliées, ou ce qui utilise un symbole (`--code`) | ~25 ms depuis l’index, sans lire aucun fichier |
| `grep <regex> [<path>]` | vous cherchez du texte dans un checkout ou un dossier ; `--glob`, `--context`, `--count`, `--files` et `--json` règlent la sortie | seuls les fichiers suivis par git sont lus, donc ni `target/` ni `node_modules/` ; 200 lignes au plus, et il dit ce qu’il a laissé de côté |
| `files <glob> [<path>]` | vous cherchez des fichiers par leur nom ; `--size` et `--mtime` ajoutent chacun une colonne | les mêmes fichiers que `grep`, triés, sans démarrer git |
| `size [<path>]` | vous voulez connaître la taille d’un dossier ou le nombre de lignes des fichiers ; `--each` donne une ligne par chemin, `--bytes` saute le compte des lignes | octets, fichiers et lignes de ce que `grep` parcourt, sans `target/` dans le total |
| `time -- <program>` | vous voulez savoir combien de temps prend une commande ; `--vs <program>` en mesure une autre, en alternance | la commande est lancée 11 fois, directement, sans le temps qu’un shell ajoute |
| `keep <label> --q <query>` | la sortie d’une commande dépasse ~2 000 caractères et il vous en faut une partie | seules les sections utiles entrent dans le contexte ; vous pouvez chercher dans le reste plus tard |
| `fetch <url> --q <query>` | vous allez lire une page dont vous avez l’adresse | du Markdown réduit à votre question ; les adresses privées sont refusées |
| `code index` · `code duplicate` | vous voulez mettre à jour toutes les cartes de code d’un coup, ou chercher des copies dans un commit de monorepo | les symboles se trouvent sans dépenser de tokens ; une copie est repérée avant de devenir deux choses à entretenir |
| `index` | des notes ont changé hors d’une session, ou `find` ne trouve pas une note dont vous savez qu’elle existe | toutes les recherches passent par cet index ; s’il est en retard, il répond avec un vieux texte |
| `inject <text>` | un prompt a ramené des notes sans rapport | fait à la main ce que fait le hook de chaque prompt |
| `events <transcript>` | vous relisez ce qui a été décidé dans une session passée | seulement les échanges qui comptent, pas un transcript de plusieurs mégaoctets |
| `note log` · `note decision` | votre outil n’exécute pas de hooks, ou une décision a été manquée | écrit la même chose que les hooks |
| `ledger list` · `ledger promote` | le début de session signale des décisions en attente | ce qui a été capturé devient une vraie fiche de décision, ou est écarté |
| `doctor` | en premier, dès que quelque chose paraît bizarre ; aussi après une installation ou une mise à jour | le seul endroit qui dit quelle partie s’est tue |
| `rules packs` · `add` · `lock` · `check` · `guard add` | votre travail a changé et un autre groupe de règles vous irait, vous avez modifié Hard-Rules, la vérification des règles échoue, ou une règle doit vraiment s’appliquer | une règle dans un fichier est un conseil ; un guard sur chaque appel la fait respecter |
| `setup --plan` · `--apply <id>` | une nouvelle machine, un nouvel outil, une mise à jour, un changement de règles | rien n’est écrit avant que vous ayez lu le plan |
| `update --plan` | vous voulez voir s’il y a une nouvelle version | ni télémétrie ni mise à jour automatique |
| `config [<key>]` | un script a besoin du chemin du vault, ou un hook utilise le mauvais dossier | une seule source par machine, aucun chemin écrit en dur |
| `records` | le contrôle `auth` du doctor signale un échec ; d’ordinaire, ce sont les hooks qui le lancent | les journaux arrivent sur votre autre machine ; vos propres commits attendent votre accord |
| `flush` · `compile` | l’alerte de flush apparaît, ou la note d’un jour manque ; d’ordinaire, ce sont les hooks qui les lancent | une session sans flush est oubliée pour toujours |
| `post-bash --backfill <since>` | vous avez fait des commits dans un terminal, sans agent | la raison de chaque commit arrive dans le vault |
| `hubs` | une nouvelle note n’est pas encore accessible depuis `00-MOC-Root` | ces pages sont générées à partir des dossiers, jamais à la main |
| `usage` | vous voulez savoir ce qu’un mois a coûté, par projet ou par tranche de 5 heures | lu dans les transcripts de votre machine, sans rien envoyer nulle part |
| `mcp` | une app parle MCP mais n’exécute pas de hooks ; `setup` l’enregistre | le même index et la même carte du code pour les apps sans shell |
| `hook <event>` | jamais à la main : `setup` y relie chaque outil | un seul binaire sert tous les outils sur le même vault |
| `--version` | après une installation ou une mise à jour, et dans un rapport de bug | dit aussi si la recherche (SQLite FTS5) fonctionne |

## Installation à la main

La même installation, sans agent. Il vous faut `git`, `gitleaks` et l’outil que vous utilisez, par exemple
Claude Code (`claude`). Après le clone, placez les deux binaires de votre plateforme, `knowledge` et
`knowledge-code`, dans `~/.local/bin` : chaque
version a une archive signée, et [docs/verify.md](../docs/verify.md) montre comment la contrôler avant de
l’extraire (la CLI de GitHub, `gh`, sert pour l’attestation de build). Ensuite `setup` montre ce qu’il
ferait, puis le fait :

```bash
git -c advice.detachedHead=false clone --branch v0.14.0-rc.4 https://github.com/atlasatakahraman/knowledge ~/dev/knowledge
knowledge setup --plan
knowledge setup --apply <id>
```

Pas d’archive pour votre plateforme ? Lancez `cargo install --path . --locked` dans `~/dev/knowledge` :
il compile les deux binaires depuis les sources en deux à trois minutes, avec la toolchain Rust
(`rustup`), qui prend la version de Rust dans le clone.

`--plan` n’écrit rien. Il liste chaque fichier qu’il créerait ou modifierait, d’abord pour Claude Code, puis
pour les autres outils qu’il trouve, et sa dernière ligne est l’id du plan. `--apply <id>` refuse si quelque
chose a bougé entre-temps ; sinon, il applique exactement ce plan. Un nouveau vault est créé dans
`~/knowledge`, mais vous pouvez aussi prendre un dossier existant. Les options, Windows et toutes les
étapes, une par une : [docs/install.md](../docs/install.md).

## Documentation

Toutes ces pages sont en anglais : [installer](../docs/install.md) ·
[vérifier une version](../docs/verify.md) · [mettre à jour](../docs/update.md) ·
[désinstaller](../docs/remove.md) · [toutes les commandes](../docs/verbs.md) ·
[sécurité](../docs/security.md) · [dépannage](../docs/troubleshooting.md) ·
[benchmark](../docs/benchmark.md) · [architecture](../docs/architecture.md) ·
[publier une version](../docs/release.md), pour qui maintient le projet.

## Contribuer

L’organisation du code, ses crates, la configuration propre à chaque machine, la synchronisation et la CI :
[docs/architecture.md](../docs/architecture.md). Comment travailler sur ce dépôt :
[AGENTS.md](../AGENTS.md), deuxième partie. Les deux sont en anglais.

## Outils tiers

Ils s’installent depuis leur propre source ; aucune copie n’est incluse ici :

- [gitleaks](https://github.com/gitleaks/gitleaks), MIT. Il analyse chaque commit (`githooks/pre-commit`) et
  les journaux avant leur envoi. Sans lui, aucun commit n’est fait.

Les polices des images (Newsreader, Hanken Grotesk, JetBrains Mono) sont sous SIL OFL 1.1, et les icônes
viennent de [Lucide](https://lucide.dev) (ISC).

## Licence

MIT, dans le fichier `LICENSE`. Les outils tiers ci-dessus gardent leurs propres licences.

Les versions jusqu’à la 0.4.0 ont été publiées sous GPL-3.0-only et restent disponibles sous cette licence.
Depuis la 0.5.0, le projet n’accepte aucune dépendance GPL, et la licence MIT vaut donc pour l’ensemble.

---

Cette page est une traduction de [README.md](../README.md). En cas d’écart, la version anglaise fait foi.
