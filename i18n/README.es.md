<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/banner-dark.svg">
    <img alt="knowledge" src="../assets/banner-light.svg" width="880">
  </picture>
</p>

<p align="center">
  <a href="../README.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-dark.svg"><img alt="Read in English" src="../assets/badges/lang-light.svg" height="34"></picture></a>
  <a href="README.tr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-tr-dark.svg"><img alt="Türkçe oku" src="../assets/badges/lang-tr-light.svg" height="34"></picture></a>
  <picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/here-es-dark.svg"><img alt="Español" src="../assets/badges/here-es-light.svg" height="34"></picture>
  <a href="README.pt.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-pt-dark.svg"><img alt="Ler em português" src="../assets/badges/lang-pt-light.svg" height="34"></picture></a>
  <a href="README.fr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-fr-dark.svg"><img alt="Lire en français" src="../assets/badges/lang-fr-light.svg" height="34"></picture></a>
  <a href="README.de.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-de-dark.svg"><img alt="Auf Deutsch lesen" src="../assets/badges/lang-de-light.svg" height="34"></picture></a>
</p>

<p align="center">
  <a href="https://github.com/atlasatakahraman/knowledge/stargazers"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-es-dark.svg"><img alt="estrellas" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-es-light.svg" height="28"></picture></a>
  <a href="https://github.com/atlasatakahraman/knowledge/tags"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-es-dark.svg"><img alt="última versión" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-es-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="#con-qué-funciona"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/harnesses-es-dark.svg"><img alt="agentes: Claude Code, Codex, OpenCode, App de Claude" src="../assets/badges/harnesses-es-light.svg" height="28"></picture></a>
  <a href="#con-qué-funciona"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/platforms-es-dark.svg"><img alt="plataformas: Windows, Arch" src="../assets/badges/platforms-es-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/prompt-hook-es-dark.svg"><img alt="prompt hook: ~21,0 ms" src="../assets/badges/prompt-hook-es-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/guard-es-dark.svg"><img alt="guard: ~3,0 ms" src="../assets/badges/guard-es-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/tokens-es-dark.svg"><img alt="tokens: 83 % menos que grep" src="../assets/badges/tokens-es-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/find-es-dark.svg"><img alt="knowledge find: 33/33, ~40 ms" src="../assets/badges/find-es-light.svg" height="28"></picture></a>
</p>

<p align="center"><b>Conocimiento que crece contigo y con tus agentes.</b><br>
Memoria y reglas para agentes de programación. Quién eres, qué descartaste y qué
decidiste, cargado en cada sesión de cada agente que usas.</p>

<picture>
  <source media="(max-width: 1011px) and (prefers-color-scheme: dark)" srcset="../assets/hero-es-phone-dark.svg">
  <source media="(max-width: 1011px)" srcset="../assets/hero-es-phone-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-es-dark.svg">
  <img alt="Los agentes te olvidan. Quién eres y cómo trabajas se cargan primero, completos, en cada sesión. Ignoran tus reglas. Un guard en cada llamada a una herramienta rechaza lo que descartaste: git push espera tu sí. Nadie lo apunta. Las sesiones, los commits y las decisiones se registran solos. Cada herramienta guarda su propia memoria. Claude Code, Codex, OpenCode y la app de Claude comparten una sola memoria, y crece con cada sesión." src="../assets/hero-es-light.svg">
</picture>

## Qué ganas

- **Un agente que te conoce.** Quién eres y cómo trabajas se carga completo al empezar cada sesión, en
  el proyecto que sea.
- **Reglas que se cumplen.** Las eliges una vez, en lenguaje normal. Un guard revisa cada llamada a una
  herramienta: un push, un paquete nuevo o un `git reset --hard` esperan tu sí.
- **Un registro que nadie tiene que escribir.** Cada sesión deja la nota del día, una nota por cada
  commit con su porqué y las decisiones que tomaste.
- **Respuestas en vez de búsquedas.** Las notas que vienen al caso ya están ahí antes de que el agente
  lea una palabra. Para lo demás basta una llamada a `knowledge find`.
- **Una sola memoria para todas tus herramientas.** Lo que aprendió Claude Code también lo saben Codex y
  OpenCode.

Todo es Markdown normal y corriente en una carpeta tuya, el *vault*, con su propio repositorio de git.

## Cómo es una sesión

Son salidas reales, con la documentación de este repositorio como vault. Las rutas están acortadas y las
respuestas largas, recortadas.

**Escribes un prompt.** Las notas que lo responden ya están ahí antes de que el agente lea una palabra:

```text
> update knowledge to the newest release

Relevant notes from the knowledge vault (~/knowledge):
- **update** — Test versions (`v0.14.0-rc.1`) are marked as pre-releases, and GitHub never calls one …
- **verify** — …or update.md over an older version. How a release is made and signed: release.md …
- **install** — Then: update.md to update, remove.md to take it out, security.md for signing …
```

**El agente busca algo.** Lo encuentra con una sola llamada, desde cualquier carpeta, en vez de tirar de
grep y abrir un montón de archivos:

```text
$ knowledge find "check the signature on a downloaded release"
release — ~/knowledge/20-Knowledge/knowledge/release.md
  …6. Check the signature…
install — ~/knowledge/20-Knowledge/knowledge/install.md
  Each release has one archive per platform, `SHA256SUMS` over them, the maintainer's signature …
verify — ~/knowledge/20-Knowledge/knowledge/verify.md
  …Three checks, each answering a different question: | Check | Answers | Trusts | …
```

**El agente intenta algo que querías que te consultara.** El guard contesta antes de que se ejecute:

```text
$ npm install zod
ask: dependency-add (never-add-a-dependency-without-asking-first): a new dependency waits for the
owner's yes, after a compared question (Hard-Rules § Dependencies and licensing)
```

**La sesión termina.** La nota del día, los commits y las decisiones quedan escritos en el vault, y se
suben a tu propio remoto si tiene uno.

## Instalación

Pega esto en Claude Code, Codex u OpenCode:

```text
Instálame knowledge desde https://github.com/atlasatakahraman/knowledge.
Sigue su AGENTS.md: primero conóceme y luego pregúntame una sola vez antes de cambiar nada.
```

1. **Primero te conoce.** Qué desarrollas y qué estás aprendiendo, cómo te gustan las respuestas, dónde
   va el trabajo terminado, cuándo quieres tests y qué reglas te interesan. Son diez preguntas como
   mucho, cada una con una sugerencia, y puedes saltarte las que quieras. Hasta aquí solo mira: no cambia
   nada.
2. **Luego pregunta una sola vez.** Un resumen breve dice qué se va a descargar, qué carpetas y ajustes
   cambian, qué va a escribir sobre ti y qué reglas entran. Con un sí lo apruebas todo.
3. **Y se pone a trabajar.** Comprueba la firma, el checksum y el registro de compilación de la versión
   antes de descomprimir nada, instala `git`, `gitleaks` y `gh` si faltan, prepara el vault y termina con
   una revisión completa. Solo se detiene si una comprobación falla o si aparece algo que el resumen no
   decía.

En un Windows 11 recién instalado tardó entre 8 y 12 minutos, unos 4 de ellos en descargas. Los avisos de
permiso de tu agente seguirán apareciendo, y solo tendrás que iniciar sesión en GitHub si quieres guardar
allí una copia privada de tu vault. ¿Prefieres hacerlo tú? Los pasos están en
[Instalación a mano](#instalación-a-mano).

## Con qué funciona

| | Memoria y reglas | Si algo choca con una regla |
|---|---|---|
| **Claude Code** | En cada sesión | El guard te pregunta o lo rechaza |
| **Codex** | En cada sesión | El guard lo rechaza, porque Codex no puede preguntar |
| **OpenCode** | En cada sesión | El guard lo rechaza |
| **App de Claude** | Busca, lee y escribe notas en un chat | Sin guard: el chat no ejecuta comandos |

Hay versiones para Windows, macOS y Linux, todas en x64 y ARM. Donde se ha probado de principio a fin es
en Windows y Arch Linux. Más detalles en [Las herramientas, en detalle](#las-herramientas-en-detalle).

## Tus datos y la red

- **El vault es Markdown en tu propio repositorio de git.** Lo único que se guarda fuera son los índices
  de cada equipo, junto a tu configuración, y se reconstruyen a partir de las notas en cosa de un segundo.
- **Sin telemetría.** Ningún hook se conecta a un servidor nuestro y nada busca actualizaciones por su
  cuenta.
- **Lo que sí usa la red:** `git pull` y la subida de los registros, hacia el remoto de tu vault;
  `fetch`, cuando lo ejecutas tú o lo ejecuta el agente; `update --plan`, cuando lo ejecutas tú; y las notas que se
  escriben después de una sesión, con la CLI y la cuenta de tu propio agente.
- **Lo que nunca lee:** las credenciales de tus agentes. knowledge ejecuta la CLI del agente y deja que
  ella misma inicie sesión.

La lista completa, y qué direcciones rechaza `fetch`: [docs/security.md](../docs/security.md).

## Comandos del día a día

Casi siempre los ejecuta tu agente. Estos seis conviene que los conozcas tú también:

| Comando | Para qué sirve |
|---|---|
| `knowledge find "<question>"` | ¿Qué escribí o decidí sobre esto? |
| `knowledge graph <note> <note>` | ¿Cómo se relacionan estas dos notas? |
| `knowledge doctor --pretty` | ¿Funciona todo? Lo primero que hay que mirar si algo parece raro |
| `knowledge update --plan` | ¿Hay una versión nueva? ¿Cómo la instalo? |
| `/knowledge new <kind>` | En una sesión: escribe una nota, una decisión o un plan en el vault |
| `/knowledge-interview` | En una sesión: profundiza en quién eres y en cuáles son tus reglas |

## Hazlo tuyo

La instalación te deja un vault pequeño que ya te conoce y que crece con cada sesión.

### Tu primera sesión en un vault nuevo

- **Cuenta más sobre ti.** `/knowledge-interview` pregunta, tema por tema, por lo que sigue en blanco. O
  abre `00-Meta/Identity.md` y escribe.
- **Cambia tus reglas.** Edita `00-Meta/Hard-Rules.md` y después ejecuta `knowledge rules lock`.
  `knowledge rules packs` muestra los grupos de reglas que todavía puedes añadir.
- **Apunta las preguntas que el vault siempre debe saber responder,** en `00-Meta/retrieval-cases.json`.
  `knowledge doctor` las hace cada vez, así que te enteras en cuanto una nota deja de encontrarse.
- **Abre el vault en Obsidian, si te gusta.** Muestra las notas como páginas enlazadas y en un grafo.
  Nada de esto lo necesita.

## Cómo funciona

Un único binario nativo, `knowledge`, atiende todos los hooks. Ninguno arranca un runtime de JavaScript, y
el índice del vault es un solo archivo SQLite en cada equipo.

- **Al empezar la sesión** se carga completo quién eres y cuáles son tus reglas, se hace pull del vault y
  vuelve a su sitio cualquier regla que haya cambiado sin pasar por `rules lock`.
- **Cada prompt** recibe los nombres de las notas que lo responden, con su mejor pasaje (~21,0 ms).
- **Cada llamada a una herramienta** pasa antes por el guard (~3,0 ms). Si choca con una regla, la
  respuesta es `deny` o `ask`, con el id de la regla.
- **Al terminar la sesión** se escriben la nota del día, las notas de los commits y las decisiones, y se
  suben solo esos registros.
- **Cuando haga falta:** `knowledge find` busca en las notas, en la documentación de los repositorios y en
  las salidas guardadas, y `knowledge graph` muestra cómo se relacionan las notas. `find --code` y
  `graph --code` dicen dónde se define un símbolo y quién lo usa. `keep` y `fetch` guardan salidas largas
  y páginas web para poder buscar en ellas después.
- **`knowledge doctor`** lo revisa todo de una vez: el índice, las preguntas que el vault siempre debe
  saber responder, los enlaces, los registros y las reglas. Si al empezar la sesión no dice nada, todo va
  bien.

Qué escribe cada hook y cuándo: `template/00-Meta/Hook-Lifecycle.md`. Todos los comandos, con salidas
reales: [docs/verbs.md](../docs/verbs.md).

### Las reglas y el guard

`00-Meta/Hard-Rules.md` es siempre una sola nota y se carga completa. Cada sección `##` es un grupo de
reglas. Cada regla es un punto de lista que empieza con una línea en negrita, y de esa línea sale su id.
Lo que no cabe en el texto está en `00-Meta/rules.lock` (JSON, seguido por git): el grupo de cada regla,
su tipo, dónde se aplica, el hash de su texto completo y los guards. Al texto que se carga no se le añade
nada. Cuando edites la nota, ejecuta `knowledge rules lock` o deja que lo haga el agente: el guard te
preguntará antes.

- **El guard** (`hook pre-tool`, en el evento previo a cada llamada de shell, edición o MCP) separa la
  línea de shell en partes y palabras y responde `deny` o `ask` con el id de la regla. Solo lee
  `rules.lock`. Si lo permite, no muestra nada. Si el lock falta o está dañado, también lo permite, pero
  deja una línea en stderr.
- **El backstop**, la última barrera, es `githooks/pre-commit`. Ejecuta el hook del propio repositorio,
  después gitleaks y por último `rules check --staged`, que frena un commit si incluye un archivo vetado
  por un guard (como `package-lock.json`) o si Hard-Rules no coincide con el lock. `setup` lo instala en
  el vault, en el checkout de este repositorio y en cada checkout que nombre una página de `10-Repos`.
- **La restauración.** Al empezar cada sesión se ejecuta `rules check --restore`. Si una regla no coincide
  con el lock y `HEAD` sí, la regla vuelve a como está en `HEAD` y una línea te lo dice. Si `HEAD` tampoco
  coincide, el doctor marca FAIL hasta que ejecutes `rules lock` o deshagas el cambio.

**Lo que no puede impedir.** Un agente que ejecuta código con tu usuario puede cambiar cualquier archivo
que puedas cambiar tú. El guard te pide permiso para las formas directas: un Edit, `sed -i`, una redirección,
`Set-Content`. Lo que no puede juzgar es un comando metido dentro de otra cosa (el `-e` de un intérprete,
una sustitución, un escape). Eso se detecta después, con la restauración de la siguiente sesión y con el
doctor.

## Por qué no basta un archivo de memoria

Un archivo de memoria funciona hasta que el agente se olvida de leerlo, o lee la copia de otra carpeta: la
propia memoria de Claude Code está separada por directorio de trabajo. Cada herramienta guarda la suya,
así que lo que aprendió Codex nunca llega a Claude Code. Y una regla escrita en un archivo es un consejo:
nada detiene la llamada que se la salta.

Aquí el hook se ejecuta aunque el agente no se acuerde. Tus reglas se cargan completas en cada sesión de
cada herramienta, un guard hace cumplir las que un comando puede romper, y los registros los escriben los
hooks, no la buena voluntad del agente. Un sistema así no avisa cuando falla, simplemente se queda
callado. Por eso cada parte tiene quien la vigile: `template/00-Meta/Why-This-Exists.md`.

## Las herramientas, en detalle

En la documentación, una herramienta de estas se llama *harness*. «Verificado» significa probado en una
sesión real sobre una instalación real: en Windows (2026-11-23) y en Arch (2026-11-25; Claude Code y
OpenCode, porque Codex no está instalado allí). Además, el código que conecta cada una se ejecuta en CI
sobre instalaciones de ejemplo.

| Herramienta | Qué recibe | Qué hace cumplir las reglas | Estado |
|---|---|---|---|
| Claude Code | Identity y Hard-Rules completos, importados en `~/.claude/CLAUDE.md`; los hooks del plugin en nueve eventos; `/knowledge`; el mapa del código (`knowledge find --code`, `graph --code`) | El guard en `PreToolUse` (llamadas de shell, edición y MCP), con deny y ask; la restauración al empezar la sesión; el backstop de pre-commit | Verificado |
| Codex CLI | El mismo texto, escrito completo en `~/.codex/AGENTS.md`; los hooks del plugin en ocho eventos, fijados a la versión del binario; `/knowledge` a través de `~/.agents/skills`; `knowledge` por MCP, con el mapa del código | El guard en `PreToolUse` (`Bash`, `apply_patch`, llamadas MCP), solo deny: una regla ask pasa a ser deny, porque Codex no puede preguntar; los hooks no se ejecutan hasta que los revisas; restauración y backstop | Verificado |
| OpenCode | El mismo texto, en `~/.config/opencode/AGENTS.md`; un plugin que hace de puente en ocho eventos, siete de los cuales ejecutan el binario; `/knowledge` | El guard en `execute.before` (`shell`, `edit`, `write`, `patch`), solo deny; restauración y backstop | Verificado; los eventos de compactar y borrar una sesión solo ocurren en la app interactiva y no se pudieron probar |
| App de Claude, chat | `knowledge mcp`: `find`, `graph`, `read` y `note`, que pregunta antes de escribir | Nada: no hay shell ni hooks, así que no hay llamadas que vigilar | Verificado |
| Codex en la app de ChatGPT | Los hooks del plugin de Codex, una vez que los apruebas en la CLI | Como Codex; los hooks sin aprobar se omiten sin avisar | Hecho, sin verificar |
| Cualquier otra (`generic`) | El mismo texto en el archivo que tú indiques, `knowledge find` y `graph`, y `knowledge note` para escribir en el vault | Nada mientras se ejecuta: las reglas son solo texto. El backstop de pre-commit sigue funcionando en cada clon que preparó `setup` | Hecho, sin verificar |

Cómo se añade una herramienta: [docs/architecture.md](../docs/architecture.md#harnesses).

## Todos los comandos

Todos son comandos de un mismo binario, `knowledge`. `knowledge <verb> --help` explica cómo, cuándo y por
qué usar cada uno, y no ejecuta nada. Todas las opciones, con salidas reales:
[docs/verbs.md](../docs/verbs.md).

| Comando | Cuándo usarlo | Por qué |
|---|---|---|
| `find <query>` | quieres saber qué dice el vault sobre un tema y los MOC no lo aclaran; `--captures`, `--repo` y `--code` buscan en salidas guardadas, documentación de repositorios y símbolos | una sola llamada trae la nota y el pasaje que buscabas, sin cargar archivos enteros en el contexto |
| `graph <note> [<note>]` | quieres saber cómo se relacionan dos notas o quién usa un símbolo (`--code`) | ~25 ms desde el índice, sin leer ningún archivo |
| `grep <regex> [<path>]` | buscas texto en un checkout o una carpeta; `--glob`, `--context`, `--count`, `--files` y `--json` ajustan el resultado | mira solo los archivos que sigue git, así que nada de `target/` ni `node_modules/`; 200 líneas como máximo, y dice qué dejó fuera |
| `files <glob> [<path>]` | buscas archivos por su nombre; `--size` y `--mtime` añaden una columna cada uno | los mismos archivos que mira `grep`, ordenados y sin arrancar git |
| `size [<path>]` | quieres saber cuánto ocupa una carpeta o cuántas líneas tienen los archivos; `--each` da una fila por ruta y `--bytes` se salta el recuento de líneas | bytes, archivos y líneas de lo que mira `grep`, sin sumar `target/` |
| `time -- <program>` | quieres saber cuánto tarda un comando; `--vs <program>` mide otro, alternándolos | lo ejecuta 11 veces y lo arranca directamente, sin el tiempo que añade un shell |
| `keep <label> --q <query>` | la salida de un comando pasa de ~2.000 caracteres y necesitas una parte | al contexto llegan solo las secciones que vienen al caso; en el resto puedes buscar después |
| `fetch <url> --q <query>` | vas a leer una página cuya dirección ya tienes | Markdown recortado a tu consulta; las direcciones privadas se rechazan |
| `code index` · `code duplicate` | quieres poner al día todos los mapas de código de una vez, o buscar copias en un commit de un monorepo | los símbolos se encuentran sin gastar tokens; una copia se detecta antes de que haya que mantener dos |
| `index` | las notas cambiaron fuera de una sesión, o `find` no encuentra una nota que sabes que existe | todas las búsquedas usan este índice; si está atrasado, responde con texto viejo |
| `inject <text>` | un prompt trajo notas que no venían al caso | hace a mano lo mismo que el hook de cada prompt |
| `events <transcript>` | repasas qué se decidió en una sesión anterior | solo los turnos que importan, no un transcript de varios megas |
| `note log` · `note decision` | tu herramienta no ejecuta hooks, o se escapó una decisión | escribe lo mismo que escribirían los hooks |
| `ledger list` · `ledger promote` | al empezar la sesión se avisa de que hay decisiones pendientes | lo capturado pasa a ser un registro de decisión o se descarta |
| `doctor` | lo primero cuando algo parezca raro; también después de instalar o actualizar | el único sitio que dice qué parte se quedó callada |
| `rules packs` · `add` · `lock` · `check` · `guard add` | tu trabajo cambió y ahora te sirve otro grupo de reglas, editaste Hard-Rules, falló la revisión de las reglas, o hay que hacer cumplir una | una regla en un archivo es un consejo; un guard en cada llamada la hace cumplir |
| `setup --plan` · `--apply <id>` | un equipo o una herramienta nuevos, una actualización, un cambio en las reglas | no se escribe nada hasta que hayas leído el plan |
| `update --plan` | quieres ver si hay una versión nueva | sin telemetría ni actualizaciones automáticas |
| `config [<key>]` | un script necesita la ruta del vault, o un hook usa la carpeta equivocada | una sola fuente por equipo, sin rutas escritas a mano |
| `records` | la comprobación `auth` del doctor señala un fallo; normalmente lo ejecutan los hooks | los registros llegan a tu otro equipo; tus propios commits esperan tu sí |
| `flush` · `compile` | salta el aviso de flush, o falta la nota de un día; normalmente los ejecutan los hooks | una sesión sin flush no se recuerda nunca |
| `post-bash --backfill <since>` | hiciste commits en una terminal, sin agente | el porqué de cada commit queda en el vault |
| `hubs` | todavía no se llega a una nota nueva desde `00-MOC-Root` | esas páginas se generan a partir de las carpetas, nunca a mano |
| `usage` | quieres saber cuánto costó un mes, por proyecto o por ventanas de 5 horas | se lee de los transcripts de tu equipo y no se envía a ninguna parte |
| `mcp` | una app habla MCP pero no ejecuta hooks; `setup` la registra | el mismo índice y el mismo mapa del código para apps sin shell |
| `hook <event>` | a mano, nunca: `setup` conecta cada herramienta | un solo binario atiende a todas sobre el mismo vault |
| `--version` | después de instalar o actualizar, y al informar de un error | dice también si funciona la búsqueda (SQLite FTS5) |

## Instalación a mano

La misma instalación, sin agente. Necesitas `git`, `gitleaks` y la herramienta que uses, por ejemplo
Claude Code (`claude`). Después de clonar, pon los dos binarios de tu plataforma, `knowledge` y
`knowledge-code`, en `~/.local/bin`: cada versión
tiene un archivo comprimido y firmado, y [docs/verify.md](../docs/verify.md) explica cómo comprobarlo antes
de extraerlo (la CLI de GitHub, `gh`, hace falta para el registro de compilación). Luego `setup` enseña lo
que haría, y lo hace:

```bash
git -c advice.detachedHead=false clone --branch v0.14.0-rc.4 https://github.com/atlasatakahraman/knowledge ~/dev/knowledge
knowledge setup --plan
knowledge setup --apply <id>
```

¿No hay un archivo para tu plataforma? Ejecuta `cargo install --path . --locked` dentro de
`~/dev/knowledge`: compila los dos binarios desde el código fuente en dos o tres minutos, con la
toolchain de Rust (`rustup`), que toma la versión de Rust del clon.

`--plan` no escribe nada. Enumera cada archivo que crearía o cambiaría, primero para Claude Code y después
para las demás herramientas que encuentre, y su última línea es el id del plan. `--apply <id>` se niega si
algo cambió entretanto; si no, aplica exactamente ese plan. El vault nuevo queda en `~/knowledge`, aunque
también puedes usar una carpeta que ya tengas. Opciones, Windows y todos los pasos, uno por uno:
[docs/install.md](../docs/install.md).

## Documentación

Todas estas páginas están en inglés: [instalar](../docs/install.md) ·
[comprobar una versión](../docs/verify.md) · [actualizar](../docs/update.md) ·
[desinstalar](../docs/remove.md) · [todos los comandos](../docs/verbs.md) ·
[seguridad](../docs/security.md) · [resolver problemas](../docs/troubleshooting.md) ·
[benchmark](../docs/benchmark.md) · [arquitectura](../docs/architecture.md) ·
[publicar una versión](../docs/release.md), para quien mantiene el proyecto.

## Contribuir

Cómo está organizado el código, sus crates, la configuración de cada equipo, la sincronización y CI:
[docs/architecture.md](../docs/architecture.md). Cómo trabajar en este repositorio:
[AGENTS.md](../AGENTS.md), segunda parte. Ambos están en inglés.

## Herramientas de terceros

Se instalan desde su propio origen; aquí no se incluye ninguna copia:

- [gitleaks](https://github.com/gitleaks/gitleaks), MIT. Analiza cada commit (`githooks/pre-commit`) y los
  registros antes de subirlos. Sin él no se hace ningún commit.

Las fuentes de las imágenes (Newsreader, Hanken Grotesk, JetBrains Mono) son SIL OFL 1.1, y los iconos son
de [Lucide](https://lucide.dev) (ISC).

## Licencia

MIT, en el archivo `LICENSE`. Las herramientas de terceros de arriba conservan sus propias licencias.

Las versiones hasta la 0.4.0 se publicaron bajo GPL-3.0-only y siguen disponibles con esa licencia. Desde
la 0.5.0 el proyecto no incorpora ninguna dependencia GPL, así que la licencia MIT vale para todo.

---

Esta página es una traducción de [README.md](../README.md). Si hay diferencias, vale la versión en inglés.
