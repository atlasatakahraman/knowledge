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
  <a href="README.fr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-fr-dark.svg"><img alt="Lire en français" src="../assets/badges/lang-fr-light.svg" height="34"></picture></a>
  <picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/here-de-dark.svg"><img alt="Deutsch" src="../assets/badges/here-de-light.svg" height="34"></picture>
</p>

<p align="center">
  <a href="https://github.com/atlasatakahraman/knowledge/stargazers"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-de-dark.svg"><img alt="Sterne" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-de-light.svg" height="28"></picture></a>
  <a href="https://github.com/atlasatakahraman/knowledge/tags"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-de-dark.svg"><img alt="neueste Version" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-de-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="#womit-es-funktioniert"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/harnesses-de-dark.svg"><img alt="Agenten: Claude Code, Codex, OpenCode, Claude-App" src="../assets/badges/harnesses-de-light.svg" height="28"></picture></a>
  <a href="#womit-es-funktioniert"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/platforms-de-dark.svg"><img alt="Plattformen: Windows, Arch" src="../assets/badges/platforms-de-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/prompt-hook-de-dark.svg"><img alt="prompt hook: ~21,0 ms" src="../assets/badges/prompt-hook-de-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/guard-de-dark.svg"><img alt="guard: ~3,0 ms" src="../assets/badges/guard-de-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/tokens-de-dark.svg"><img alt="Tokens: 83 % weniger als grep" src="../assets/badges/tokens-de-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/find-de-dark.svg"><img alt="knowledge find: 33/33, ~40 ms" src="../assets/badges/find-de-light.svg" height="28"></picture></a>
</p>

<p align="center"><b>Wissen, das mit dir und deinen Agenten wächst.</b><br>
Gedächtnis und Regeln für Coding-Agenten. Wer du bist, was du ausgeschlossen und
was du entschieden hast, geladen in jede Sitzung jedes Agenten, den du nutzt.</p>

<picture>
  <source media="(max-width: 1011px) and (prefers-color-scheme: dark)" srcset="../assets/hero-de-phone-dark.svg">
  <source media="(max-width: 1011px)" srcset="../assets/hero-de-phone-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-de-dark.svg">
  <img alt="Agenten vergessen dich. Wer du bist und wie du arbeitest, lädt zuerst, vollständig, in jeder Sitzung. Sie ignorieren deine Regeln. Ein Guard bei jedem Tool-Aufruf verweigert, was du ausgeschlossen hast: git push wartet auf dein Ja. Niemand schreibt es auf. Sitzungen, Commits und Entscheidungen zeichnen sich selbst auf. Jedes Tool hat sein eigenes Gedächtnis. Claude Code, Codex, OpenCode und die Claude-App teilen ein Gedächtnis, und es wächst mit jeder Sitzung." src="../assets/hero-de-light.svg">
</picture>

## Was du davon hast

- **Ein Agent, der dich kennt.** Wer du bist und wie du arbeitest, wird zu Beginn jeder Sitzung vollständig
  geladen, egal in welchem Projekt.
- **Regeln, die halten.** Du wählst sie einmal aus, in normaler Sprache. Ein Guard prüft jeden Tool-Aufruf:
  Ein Push, ein neues Paket oder ein `git reset --hard` wartet auf dein Ja.
- **Aufzeichnungen, die niemand schreiben muss.** Jede Sitzung hinterlässt ihre Tagesnotiz, zu jedem Commit
  eine Notiz mit seinem Grund und die Entscheidungen, die du getroffen hast.
- **Antworten statt Suchen.** Die Notizen, die zu deinem Prompt passen, sind schon da, bevor der Agent ein
  Wort liest. Für alles Weitere reicht ein Aufruf von `knowledge find`.
- **Ein Gedächtnis für alle Tools.** Was Claude Code gelernt hat, wissen auch Codex und OpenCode.

Das alles ist einfaches Markdown in einem Ordner, der dir gehört, dem *Vault*, mit eigenem Git-Repository.

## So läuft eine Sitzung ab

Die Ausgaben sind echt, mit der Dokumentation dieses Repositorys als Vault. Pfade sind verkürzt, lange
Antworten gekürzt.

**Du schreibst einen Prompt.** Die Notizen mit der Antwort sind schon da, bevor der Agent ein Wort liest:

```text
> update knowledge to the newest release

Relevant notes from the knowledge vault (~/knowledge):
- **update** — Test versions (`v0.14.0-rc.1`) are marked as pre-releases, and GitHub never calls one …
- **verify** — …or update.md over an older version. How a release is made and signed: release.md …
- **install** — Then: update.md to update, remove.md to take it out, security.md for signing …
```

**Der Agent schlägt etwas nach.** Ein Aufruf genügt, aus jedem Ordner, statt grep und einem Stapel Dateien:

```text
$ knowledge find "check the signature on a downloaded release"
release — ~/knowledge/20-Knowledge/knowledge/release.md
  …6. Check the signature…
install — ~/knowledge/20-Knowledge/knowledge/install.md
  Each release has one archive per platform, `SHA256SUMS` over them, the maintainer's signature …
verify — ~/knowledge/20-Knowledge/knowledge/verify.md
  …Three checks, each answering a different question: | Check | Answers | Trusts | …
```

**Der Agent versucht etwas, wozu er dich erst fragen sollte.** Der Guard antwortet, bevor der Befehl läuft:

```text
$ npm install zod
ask: dependency-add (never-add-a-dependency-without-asking-first): a new dependency waits for the
owner's yes, after a compared question (Hard-Rules § Dependencies and licensing)
```

**Die Sitzung endet.** Die Tagesnotiz, die Commits und die Entscheidungen werden in den Vault geschrieben
und in dein eigenes Remote gepusht, wenn es eines gibt.

## Installation

Füge das in Claude Code, Codex oder OpenCode ein:

```text
Installiere knowledge für mich von https://github.com/atlasatakahraman/knowledge.
Folge der AGENTS.md dort: Lerne mich zuerst kennen und frag mich dann ein einziges Mal, bevor du etwas änderst.
```

1. **Erst lernt er dich kennen.** Was du entwickelst und was du gerade lernst, wie du Antworten magst, wohin
   fertige Arbeit geht, wann du Tests willst und welche Regeln du möchtest. Es sind höchstens zehn Fragen,
   jede mit einem Vorschlag, und du kannst jede überspringen. Bis hierhin schaut er sich nur um, geändert
   wird nichts.
2. **Dann fragt er ein einziges Mal.** Eine kurze Zusammenfassung sagt, was heruntergeladen wird, welche
   Ordner und Einstellungen sich ändern, was über dich aufgeschrieben wird und welche Regeln dazukommen.
   Ein Ja gilt für alles.
3. **Den Rest erledigt er.** Er prüft Signatur, Prüfsumme und Build-Nachweis der Version, bevor er etwas
   entpackt, installiert `git`, `gitleaks` und `gh`, falls sie fehlen, richtet den Vault ein und prüft am
   Ende, ob alles läuft. Er hält nur an, wenn eine Prüfung fehlschlägt oder wenn etwas auftaucht, das nicht
   in der Zusammenfassung stand.

Auf einem frischen Windows 11 hat das 8 bis 12 Minuten gedauert, rund 4 davon für Downloads. Die Rückfragen
deines Agenten zu Berechtigungen kommen trotzdem, und bei GitHub musst du dich nur anmelden, wenn dort eine
private Kopie deines Vaults liegen soll. Du machst es lieber selbst? Die Schritte stehen unter
[Installation von Hand](#installation-von-hand).

## Womit es funktioniert

| | Gedächtnis und Regeln | Wenn eine Regel greift |
|---|---|---|
| **Claude Code** | In jeder Sitzung | Der Guard fragt dich oder lehnt ab |
| **Codex** | In jeder Sitzung | Der Guard lehnt ab, weil Codex nicht fragen kann |
| **OpenCode** | In jeder Sitzung | Der Guard lehnt ab |
| **Claude-App** | Findet, liest und schreibt Notizen in einem Chat | Kein Guard: Der Chat führt keine Befehle aus |

Fertige Versionen gibt es für Windows, macOS und Linux, jeweils für x64 und ARM. Von Anfang bis Ende
durchgespielt wurde es unter Windows und Arch Linux. Mehr dazu unter
[Alle Tools im Detail](#alle-tools-im-detail).

## Deine Daten und das Netz

- **Der Vault ist einfaches Markdown in deinem eigenen Git-Repository.** Außerhalb davon liegen nur die
  Indizes des jeweiligen Rechners neben deiner Konfiguration, und die entstehen in etwa einer Sekunde neu
  aus den Notizen.
- **Keine Telemetrie.** Kein Hook meldet sich bei einem Server von uns, und nichts sucht von allein nach
  Updates.
- **Was ins Netz geht:** `git pull` und der Push der Aufzeichnungen, zum Remote deines Vaults; `fetch`, wenn
  du oder der Agent es aufruft; `update --plan`, wenn du es aufrufst; und die Notizen, die nach einer Sitzung
  entstehen, über die CLI und das Konto deines eigenen Agenten.
- **Was nie gelesen wird:** die Zugangsdaten deiner Agenten. knowledge startet die CLI des Agenten, und die
  meldet sich selbst an.

Die ganze Liste, und welche Adressen `fetch` ablehnt: [docs/security.md](../docs/security.md).

## Befehle für jeden Tag

Meistens führt sie dein Agent aus. Diese sechs solltest du auch selbst kennen:

| Befehl | Wofür er da ist |
|---|---|
| `knowledge find "<question>"` | Was habe ich dazu geschrieben oder entschieden? |
| `knowledge graph <note> <note>` | Wie hängen diese beiden Notizen zusammen? |
| `knowledge doctor --pretty` | Läuft alles? Hier schaust du zuerst nach, wenn etwas komisch wirkt |
| `knowledge update --plan` | Gibt es eine neue Version, und wie bekomme ich sie? |
| `/knowledge new <kind>` | In einer Sitzung: schreibt eine Notiz, eine Entscheidung oder einen Plan in den Vault |
| `/knowledge-interview` | In einer Sitzung: stellt dir Fragen, um dich und deine Regeln besser kennenzulernen |

## Mach es zu deinem

Nach der Installation hast du einen kleinen Vault, der dich schon kennt und mit jeder Sitzung wächst.

### Deine erste Sitzung in einem neuen Vault

- **Erzähl mehr von dir.** `/knowledge-interview` fragt Thema für Thema nach dem, was noch leer ist. Oder du
  öffnest `00-Meta/Identity.md` und schreibst selbst.
- **Ändere deine Regeln.** Bearbeite `00-Meta/Hard-Rules.md` und führe dann `knowledge rules lock` aus.
  `knowledge rules packs` zeigt, welche Regelgruppen du noch hinzufügen kannst.
- **Schreib die Fragen auf, die der Vault immer beantworten muss,** in `00-Meta/retrieval-cases.json`.
  `knowledge doctor` stellt sie jedes Mal, also merkst du es, wenn eine Notiz nicht mehr gefunden wird.
- **Öffne den Vault in Obsidian, wenn du magst.** Dort siehst du die Notizen als verlinkte Seiten und als
  Graph. Nötig ist es für nichts.

## So funktioniert es

Ein einziges natives Programm, `knowledge`, beantwortet alle Hooks. Keiner davon startet eine
JavaScript-Runtime, und der Index des Vaults ist auf jedem Rechner eine einzige SQLite-Datei.

- **Beim Start der Sitzung** wird vollständig geladen, wer du bist und welche Regeln gelten. Der Vault wird
  gepullt, und jede Regel, die ohne `rules lock` geändert wurde, kommt in ihren alten Stand zurück.
- **Jeder Prompt** bekommt die Namen der Notizen, die ihn beantworten, mit der besten Stelle daraus
  (~21,0 ms).
- **Jeder Tool-Aufruf** geht zuerst durch den Guard (~3,0 ms). Greift eine Regel, lautet die Antwort `deny`
  oder `ask`, mit der ID der Regel.
- **Am Ende der Sitzung** werden die Tagesnotiz, die Commit-Notizen und die Entscheidungen geschrieben, und
  nur diese Aufzeichnungen werden gepusht.
- **Bei Bedarf:** `knowledge find` durchsucht Notizen, die Dokumentation deiner Repositorys und gespeicherte
  Ausgaben, `knowledge graph` zeigt, wie Notizen zusammenhängen. `find --code` und `graph --code` sagen dir,
  wo ein Symbol definiert ist und wer es benutzt. `keep` und `fetch` speichern lange Ausgaben und Webseiten,
  damit du sie später durchsuchen kannst.
- **`knowledge doctor`** prüft alles auf einmal: den Index, die Fragen, die der Vault immer beantworten muss,
  die Links, die Aufzeichnungen und die Regeln. Meldet er beim Start der Sitzung nichts, ist alles in
  Ordnung.

Was welcher Hook wann schreibt: `template/00-Meta/Hook-Lifecycle.md`. Alle Befehle mit echten Ausgaben:
[docs/verbs.md](../docs/verbs.md).

### Regeln und der Guard

`00-Meta/Hard-Rules.md` bleibt eine einzige Notiz und wird vollständig geladen. Jeder `##`-Abschnitt ist eine
Regelgruppe. Jede Regel ist ein Listenpunkt, der mit einer fett gedruckten Zeile beginnt, und aus dieser
Zeile entsteht ihre ID. Was nicht in den Text passt, steht in `00-Meta/rules.lock` (JSON, von Git verfolgt):
zu jeder Regel ihre Gruppe, ihre Art, wo sie durchgesetzt wird und der Hash ihres ganzen Textes, dazu die
Guards. Dem geladenen Text wird nichts hinzugefügt. Wenn du die Notiz bearbeitet hast, führst du
`knowledge rules lock` aus oder überlässt es dem Agenten: Der Guard fragt dich vorher.

- **Der Guard** (`hook pre-tool`, auf dem Event vor jedem Shell-, Edit- und MCP-Aufruf) zerlegt eine
  Shell-Zeile in Abschnitte und Wörter und antwortet mit `deny` oder `ask` und der ID der Regel. Er liest nur
  `rules.lock`. Erlaubt er etwas, gibt er nichts aus. Fehlt das Lock oder ist es beschädigt, erlaubt er es
  ebenfalls und schreibt eine Zeile auf stderr.
- **Der Backstop**, die letzte Absicherung, ist `githooks/pre-commit`. Er startet den eigenen Hook des
  Repositorys, dann gitleaks und zuletzt `rules check --staged`. Dieser letzte Schritt stoppt einen Commit, der eine vom Guard
  verbotene Datei enthält (etwa `package-lock.json`) oder dessen Hard-Rules nicht zum Lock passt. `setup`
  richtet ihn im Vault ein, im Checkout dieses Repositorys und in jedem Checkout, den eine Seite in
  `10-Repos` nennt.
- **Die Wiederherstellung.** Beim Start jeder Sitzung läuft `rules check --restore`. Weicht eine Regel vom
  Lock ab und stimmt `HEAD` mit ihm überein, kommt die Regel aus `HEAD` zurück, und eine Zeile sagt es dir.
  Stimmt auch `HEAD` nicht, meldet der Doctor FAIL, bis du `rules lock` ausführst oder die Änderung
  zurücknimmst.

**Was er nicht verhindern kann.** Ein Agent, der unter deinem Konto Code ausführt, kann jede Datei ändern,
die du ändern kannst. Die direkten Wege legt der Guard dir vor: ein Edit, `sed -i`, eine Umleitung,
`Set-Content`. Nicht beurteilen kann er einen Befehl, der in etwas anderem steckt (im `-e` eines
Interpreters, in einer Ersetzung, hinter einem Escape). So etwas fällt erst danach auf, bei der
Wiederherstellung zu Beginn der nächsten Sitzung und im Doctor.

## Warum eine Gedächtnisdatei nicht reicht

Eine Gedächtnisdatei funktioniert, bis der Agent vergisst, sie zu lesen, oder die Kopie aus einem anderen
Ordner liest: Selbst das Gedächtnis von Claude Code ist nach Arbeitsverzeichnis getrennt. Jedes Tool führt
sein eigenes, also kommt das, was Codex gelernt hat, nie bei Claude Code an. Und eine Regel in einer Datei ist
nur ein Rat. Nichts hält den Aufruf auf, der sie bricht.

Hier läuft ein Hook, ob der Agent daran denkt oder nicht. Deine Regeln werden in jeder Sitzung jedes Tools
vollständig geladen, ein Guard setzt die durch, die ein Befehl brechen kann, und die Aufzeichnungen schreiben
die Hooks, unabhängig vom guten Willen des Agenten. Fällt an so einem System etwas aus, gibt es keinen
Knall, es wird nur still. Deshalb wird jeder Teil von etwas überwacht:
`template/00-Meta/Why-This-Exists.md`.

## Alle Tools im Detail

In der Dokumentation heißt ein solches Tool *Harness*. „Geprüft“ heißt: in einer echten Sitzung auf einer
echten Installation ausprobiert, unter Windows (2026-11-23) und unter Arch (2026-11-25; Claude Code und
OpenCode, Codex ist dort nicht installiert). Außerdem läuft der Code, der das jeweilige Tool anbindet, in der
CI auf Beispielinstallationen.

| Tool | Was es bekommt | Was die Regeln durchsetzt | Stand |
|---|---|---|---|
| Claude Code | Identity und Hard-Rules vollständig, in `~/.claude/CLAUDE.md` importiert; die Hooks des Plugins auf neun Events; `/knowledge`; die Code-Karte (`knowledge find --code`, `graph --code`) | Der Guard auf `PreToolUse` (Shell-, Edit- und MCP-Aufrufe) mit deny und ask; die Wiederherstellung beim Start der Sitzung; der Backstop im Pre-Commit | Geprüft |
| Codex CLI | Derselbe Text, vollständig in `~/.codex/AGENTS.md` geschrieben; die Hooks des Plugins auf acht Events, fest an die Version des Programms gebunden; `/knowledge` über `~/.agents/skills`; `knowledge` über MCP, samt Code-Karte | Der Guard auf `PreToolUse` (`Bash`, `apply_patch`, MCP-Aufrufe), nur deny: Aus einer ask-Regel wird ein deny, weil Codex nicht fragen kann; die Hooks laufen erst, wenn du sie durchgesehen hast; Wiederherstellung und Backstop | Geprüft |
| OpenCode | Derselbe Text in `~/.config/opencode/AGENTS.md`; ein Plugin als Brücke auf acht Events, von denen sieben das Programm starten; `/knowledge` | Der Guard in `execute.before` (`shell`, `edit`, `write`, `patch`), nur deny; Wiederherstellung und Backstop | Geprüft; die Events zum Komprimieren und Löschen einer Sitzung gibt es nur in der interaktiven App, sie ließen sich nicht testen |
| Claude-App, Chat | `knowledge mcp`: `find`, `graph`, `read` und `note`, das vor dem Schreiben fragt | Nichts: Es gibt weder Shell noch Hooks, also auch keinen Aufruf, den man prüfen könnte | Geprüft |
| Codex in der ChatGPT-App | Die Hooks des Codex-Plugins, sobald du sie in der CLI freigegeben hast | Wie bei Codex; nicht freigegebene Hooks werden ohne Hinweis übersprungen | Fertig, nicht geprüft |
| Jedes andere (`generic`) | Derselbe Text in einer Datei, die du angibst, `knowledge find` und `graph` sowie `knowledge note`, um in den Vault zu schreiben | Während der Arbeit nichts: Die Regeln sind nur Text. Der Backstop im Pre-Commit läuft trotzdem in jedem Klon, den `setup` eingerichtet hat | Fertig, nicht geprüft |

So kommt ein Tool dazu: [docs/architecture.md](../docs/architecture.md#harnesses).

## Alle Befehle

Alle gehören zu einem einzigen Programm, `knowledge`. `knowledge <verb> --help` erklärt, wie, wann und warum
du einen Befehl benutzt, und führt nichts aus. Alle Optionen mit echten Ausgaben:
[docs/verbs.md](../docs/verbs.md).

| Befehl | Wann | Warum |
|---|---|---|
| `find <query>` | du willst wissen, was der Vault zu einem Thema sagt, und die MOCs halfen nicht weiter; `--captures`, `--repo` und `--code` durchsuchen gespeicherte Ausgaben, die Dokumentation von Repositorys und Symbole | ein Aufruf bringt die Notiz und die passende Stelle, ohne ganze Dateien in den Kontext zu laden |
| `graph <note> [<note>]` | du willst wissen, wie zwei Notizen zusammenhängen oder wer ein Symbol benutzt (`--code`) | ~25 ms aus dem Index, keine Datei wird gelesen |
| `grep <regex> [<path>]` | du suchst Text in einem Checkout oder Ordner; `--glob`, `--context`, `--count`, `--files` und `--json` bestimmen die Ausgabe | durchsucht nur Dateien, die Git verfolgt, also weder `target/` noch `node_modules/`; höchstens 200 Zeilen, und es sagt, was es weggelassen hat |
| `files <glob> [<path>]` | du suchst Dateien nach ihrem Namen; `--size` und `--mtime` ergänzen je eine Spalte | dieselben Dateien wie bei `grep`, sortiert und ohne Git zu starten |
| `size [<path>]` | du willst wissen, wie groß ein Ordner ist oder wie viele Zeilen Dateien haben; `--each` gibt eine Zeile je Pfad aus, `--bytes` lässt das Zählen der Zeilen weg | Bytes, Dateien und Zeilen von allem, was `grep` durchsucht, ohne `target/` in der Summe |
| `time -- <program>` | du willst wissen, wie lange ein Befehl braucht; `--vs <program>` misst im Wechsel einen zweiten | startet den Befehl 11-mal und direkt, also ohne die Zeit, die eine Shell dazugibt |
| `keep <label> --q <query>` | die Ausgabe eines Befehls ist länger als ~2.000 Zeichen, und du brauchst einen Teil davon | nur die passenden Abschnitte kommen in den Kontext, den Rest kannst du später durchsuchen |
| `fetch <url> --q <query>` | du willst eine Seite lesen, deren Adresse du schon hast | Markdown, auf deine Frage gekürzt; private Adressen werden abgelehnt |
| `code index` · `code duplicate` | du willst alle Code-Karten auf einmal aktualisieren oder in einem Monorepo-Commit nach Kopien suchen | Symbole werden gefunden, ohne Tokens zu verbrauchen; eine Kopie fällt auf, bevor du zwei Stellen pflegen musst |
| `index` | Notizen wurden außerhalb einer Sitzung geändert, oder `find` übersieht eine Notiz, die es sicher gibt | jede Suche läuft über diesen Index; ist er veraltet, kommt alter Text zurück |
| `inject <text>` | ein Prompt hat unpassende Notizen gebracht | macht von Hand dasselbe wie der Hook bei jedem Prompt |
| `events <transcript>` | du willst nachsehen, was in einer früheren Sitzung entschieden wurde | nur die wichtigen Stellen, kein Transkript von mehreren Megabyte |
| `note log` · `note decision` | dein Tool führt keine Hooks aus, oder eine Entscheidung wurde nicht erfasst | schreibt dasselbe, was die Hooks schreiben würden |
| `ledger list` · `ledger promote` | beim Start der Sitzung heißt es, dass Entscheidungen warten | aus dem Erfassten wird ein richtiger Eintrag, oder es wird verworfen |
| `doctor` | als Erstes, wenn etwas komisch wirkt; auch nach Installation und Update | die einzige Stelle, die sagt, welcher Teil still geworden ist |
| `rules packs` · `add` · `lock` · `check` · `guard add` | deine Arbeit hat sich geändert und eine weitere Regelgruppe passt, du hast Hard-Rules bearbeitet, die Regelprüfung schlägt fehl, oder eine Regel soll wirklich gelten | eine Regel in einer Datei ist ein Rat, ein Guard bei jedem Aufruf setzt sie durch |
| `setup --plan` · `--apply <id>` | ein neuer Rechner, ein neues Tool, ein Update, eine Änderung an den Regeln | es wird nichts geschrieben, bevor du den Plan gelesen hast |
| `update --plan` | du willst sehen, ob es eine neue Version gibt | keine Telemetrie, keine automatischen Updates |
| `config [<key>]` | ein Skript braucht den Pfad zum Vault, oder ein Hook nimmt den falschen Ordner | eine Quelle je Rechner, nirgends fest eingetragene Pfade |
| `records` | die `auth`-Prüfung des Doctors meldet einen Fehler; normalerweise führen ihn die Hooks aus | die Aufzeichnungen kommen auf deinen anderen Rechner; deine eigenen Commits warten auf dein Ja |
| `flush` · `compile` | die Flush-Warnung erscheint, oder die Notiz eines Tages fehlt; normalerweise führen sie die Hooks aus | eine Sitzung ohne Flush ist für immer vergessen |
| `post-bash --backfill <since>` | du hast ohne Agenten im Terminal committet | der Grund jedes Commits landet im Vault |
| `hubs` | eine neue Notiz ist von `00-MOC-Root` aus noch nicht erreichbar | diese Seiten entstehen aus den Ordnern, nie von Hand |
| `usage` | du willst wissen, was ein Monat gekostet hat, nach Projekt oder in 5-Stunden-Fenstern | wird aus den Transkripten auf deinem Rechner gelesen und nirgendwohin geschickt |
| `mcp` | eine App spricht MCP, führt aber keine Hooks aus; `setup` trägt sie ein | derselbe Index und dieselbe Code-Karte für Apps ohne Shell |
| `hook <event>` | nie von Hand: `setup` schließt jedes Tool daran an | ein Programm bedient alle Tools am selben Vault |
| `--version` | nach Installation oder Update und für einen Fehlerbericht | sagt auch, ob die Suche (SQLite FTS5) funktioniert |

## Installation von Hand

Dieselbe Installation ohne Agenten. Du brauchst `git`, `gitleaks` und das Tool, das du benutzt, zum Beispiel
Claude Code (`claude`). Nach dem Klonen legst du die beiden Programme für deine Plattform, `knowledge`
und `knowledge-code`, in `~/.local/bin`: Zu jeder
Version gibt es ein signiertes Archiv, und [docs/verify.md](../docs/verify.md) zeigt, wie du es vor dem
Entpacken prüfst (die GitHub-CLI, `gh`, brauchst du für den Build-Nachweis). Dann zeigt `setup`, was es tun
würde, und tut es:

```bash
git -c advice.detachedHead=false clone --branch v0.14.0-rc.4 https://github.com/atlasatakahraman/knowledge ~/dev/knowledge
knowledge setup --plan
knowledge setup --apply <id>
```

Kein Archiv für deine Plattform? Führe `cargo install --path . --locked` in `~/dev/knowledge` aus:
Es baut die beiden Programme in zwei bis drei Minuten aus dem Quellcode, mit der Rust-Toolchain
(`rustup`), die die Rust-Version aus dem Klon nimmt.

`--plan` schreibt nichts. Es listet jede Datei auf, die es anlegen oder ändern würde, erst für Claude Code und
dann für jedes andere Tool, das es findet, und die letzte Zeile ist die ID des Plans. `--apply <id>` weigert
sich, wenn sich inzwischen etwas geändert hat, sonst führt es genau diesen Plan aus. Ein neuer Vault kommt nach
`~/knowledge`, du kannst aber auch einen vorhandenen Ordner nehmen. Optionen, Windows und jeder Schritt
einzeln: [docs/install.md](../docs/install.md).

## Dokumentation

Alle diese Seiten sind auf Englisch: [installieren](../docs/install.md) ·
[eine Version prüfen](../docs/verify.md) · [aktualisieren](../docs/update.md) ·
[entfernen](../docs/remove.md) · [alle Befehle](../docs/verbs.md) · [Sicherheit](../docs/security.md) ·
[Probleme lösen](../docs/troubleshooting.md) · [Benchmark](../docs/benchmark.md) ·
[Architektur](../docs/architecture.md) · [eine Version veröffentlichen](../docs/release.md), für alle, die das
Projekt pflegen.

## Mitmachen

Wie der Code aufgebaut ist, seine Crates, die Konfiguration je Rechner, der Abgleich und die CI:
[docs/architecture.md](../docs/architecture.md). Wie man an diesem Repository arbeitet:
[AGENTS.md](../AGENTS.md), zweiter Teil. Beides ist auf Englisch.

## Tools von Dritten

Sie werden aus ihrer eigenen Quelle installiert, hier liegt keine Kopie:

- [gitleaks](https://github.com/gitleaks/gitleaks), MIT. Prüft jeden Commit (`githooks/pre-commit`) und die
  Aufzeichnungen, bevor sie gepusht werden. Ohne gitleaks wird nichts committet.

Die Schriften in den Bildern (Newsreader, Hanken Grotesk, JetBrains Mono) stehen unter SIL OFL 1.1, die Icons
kommen von [Lucide](https://lucide.dev) (ISC).

## Lizenz

MIT, der Text steht in `LICENSE`. Für die Tools von Dritten oben gelten ihre eigenen Lizenzen.

Versionen bis 0.4.0 sind unter GPL-3.0-only erschienen und bleiben unter dieser Lizenz verfügbar. Seit 0.5.0
nimmt das Projekt keine GPL-Abhängigkeit mehr auf, damit die MIT-Lizenz für alles gilt.

---

Diese Seite ist eine Übersetzung von [README.md](../README.md). Bei Abweichungen gilt die englische Fassung.
