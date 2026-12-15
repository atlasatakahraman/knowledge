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
  <picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/here-pt-dark.svg"><img alt="Português" src="../assets/badges/here-pt-light.svg" height="34"></picture>
  <a href="README.fr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-fr-dark.svg"><img alt="Lire en français" src="../assets/badges/lang-fr-light.svg" height="34"></picture></a>
  <a href="README.de.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/lang-de-dark.svg"><img alt="Auf Deutsch lesen" src="../assets/badges/lang-de-light.svg" height="34"></picture></a>
</p>

<p align="center">
  <a href="https://github.com/atlasatakahraman/knowledge/stargazers"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-pt-dark.svg"><img alt="estrelas" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/stars-pt-light.svg" height="28"></picture></a>
  <a href="https://github.com/atlasatakahraman/knowledge/tags"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-pt-dark.svg"><img alt="última versão" src="https://raw.githubusercontent.com/atlasatakahraman/knowledge/badges/latest-pt-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="#com-o-que-funciona"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/harnesses-pt-dark.svg"><img alt="agentes: Claude Code, Codex, OpenCode, App do Claude" src="../assets/badges/harnesses-pt-light.svg" height="28"></picture></a>
  <a href="#com-o-que-funciona"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/platforms-pt-dark.svg"><img alt="plataformas: Windows, Arch" src="../assets/badges/platforms-pt-light.svg" height="28"></picture></a>
</p>
<p align="center">
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/prompt-hook-pt-dark.svg"><img alt="prompt hook: ~21,0 ms" src="../assets/badges/prompt-hook-pt-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/guard-pt-dark.svg"><img alt="guard: ~3,0 ms" src="../assets/badges/guard-pt-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/tokens-pt-dark.svg"><img alt="tokens: 83% menos que grep" src="../assets/badges/tokens-pt-light.svg" height="28"></picture></a>
  <a href="../docs/benchmark.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/badges/find-pt-dark.svg"><img alt="knowledge find: 33/33, ~40 ms" src="../assets/badges/find-pt-light.svg" height="28"></picture></a>
</p>

<p align="center"><b>Conhecimento que cresce com você e com seus agentes.</b><br>
Memória e regras para agentes de programação. Quem você é, o que você descartou e o
que você decidiu, carregado em toda sessão de todo agente que você usa.</p>

<picture>
  <source media="(max-width: 1011px) and (prefers-color-scheme: dark)" srcset="../assets/hero-pt-phone-dark.svg">
  <source media="(max-width: 1011px)" srcset="../assets/hero-pt-phone-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-pt-dark.svg">
  <img alt="Os agentes esquecem você. Quem você é e como você trabalha carregam primeiro, inteiros, em toda sessão. Eles ignoram suas regras. Um guard em cada chamada de ferramenta nega o que você descartou: git push espera o seu sim. Ninguém anota nada. Sessões, commits e decisões se registram sozinhos. Cada ferramenta tem sua própria memória. Claude Code, Codex, OpenCode e o app do Claude compartilham uma só memória, e ela cresce a cada sessão." src="../assets/hero-pt-light.svg">
</picture>

## O que você ganha

- **Um agente que conhece você.** Quem você é e como trabalha é carregado por inteiro no começo de cada
  sessão, em qualquer projeto.
- **Regras que valem de verdade.** Você escolhe uma vez, em linguagem simples. Um guard olha cada chamada
  de ferramenta: um push, um pacote novo ou um `git reset --hard` esperam o seu sim.
- **Um registro que ninguém precisa escrever.** Cada sessão deixa a nota do dia, uma nota para cada commit
  com o motivo e as decisões que você tomou.
- **Respostas em vez de buscas.** As notas que têm a ver com o seu prompt já estão ali antes de o agente
  ler uma palavra. Para o resto, basta uma chamada ao `knowledge find`.
- **Uma só memória para todas as ferramentas.** O que o Claude Code aprendeu, o Codex e o OpenCode também
  sabem.

Tudo é Markdown puro numa pasta sua, o *vault*, com o próprio repositório git.

## Como é uma sessão

As saídas são reais, com a documentação deste repositório como vault. Os caminhos foram encurtados e as
respostas longas, cortadas.

**Você digita um prompt.** As notas que respondem a ele já estão ali antes de o agente ler uma palavra:

```text
> update knowledge to the newest release

Relevant notes from the knowledge vault (~/knowledge):
- **update** — Test versions (`v0.14.0-rc.1`) are marked as pre-releases, and GitHub never calls one …
- **verify** — …or update.md over an older version. How a release is made and signed: release.md …
- **install** — Then: update.md to update, remove.md to take it out, security.md for signing …
```

**O agente procura alguma coisa.** Encontra com uma única chamada, de qualquer pasta, em vez de usar grep e
abrir um monte de arquivos:

```text
$ knowledge find "check the signature on a downloaded release"
release — ~/knowledge/20-Knowledge/knowledge/release.md
  …6. Check the signature…
install — ~/knowledge/20-Knowledge/knowledge/install.md
  Each release has one archive per platform, `SHA256SUMS` over them, the maintainer's signature …
verify — ~/knowledge/20-Knowledge/knowledge/verify.md
  …Three checks, each answering a different question: | Check | Answers | Trusts | …
```

**O agente tenta algo que você queria que ele perguntasse antes.** O guard responde antes de o comando
rodar:

```text
$ npm install zod
ask: dependency-add (never-add-a-dependency-without-asking-first): a new dependency waits for the
owner's yes, after a compared question (Hard-Rules § Dependencies and licensing)
```

**A sessão termina.** A nota do dia, os commits e as decisões são escritos no vault e enviados para o seu
próprio remoto, se ele tiver um.

## Instalação

Cole isto no Claude Code, no Codex ou no OpenCode:

```text
Instale o knowledge para mim a partir de https://github.com/atlasatakahraman/knowledge.
Siga o AGENTS.md dele: primeiro me conheça, depois me pergunte uma única vez antes de mudar qualquer coisa.
```

1. **Primeiro ele conhece você.** O que você desenvolve e o que está aprendendo, como gosta das respostas,
   para onde vai o trabalho pronto, quando quer testes e quais regras interessam. São no máximo dez
   perguntas, cada uma com uma sugestão, e você pode pular as que quiser. Até aqui ele só olha: nada muda.
2. **Depois pergunta uma única vez.** Um resumo curto diz o que vai ser baixado, quais pastas e
   configurações mudam, o que ele vai escrever sobre você e quais regras entram. Um sim aprova tudo.
3. **Aí ele faz o trabalho.** Confere a assinatura, o checksum e o registro de build da versão antes de
   descompactar qualquer coisa, instala `git`, `gitleaks` e `gh` se faltarem, prepara o vault e termina
   com uma verificação completa. Só para se alguma conferência falhar ou se aparecer algo que o resumo não
   dizia.

Num Windows 11 recém-instalado, levou de 8 a 12 minutos, uns 4 deles em downloads. Os pedidos de permissão
do seu agente continuam aparecendo, e o login no GitHub só é necessário se você quiser guardar lá uma cópia
privada do vault. Prefere fazer você mesmo? Os passos estão em [Instalação manual](#instalação-manual).

## Com o que funciona

| | Memória e regras | Quando algo esbarra numa regra |
|---|---|---|
| **Claude Code** | Em toda sessão | O guard pergunta a você ou recusa |
| **Codex** | Em toda sessão | O guard recusa, porque o Codex não consegue perguntar |
| **OpenCode** | Em toda sessão | O guard recusa |
| **App do Claude** | Encontra, lê e escreve notas num chat | Sem guard: o chat não roda comandos |

Há versões para Windows, macOS e Linux, todas em x64 e ARM. O teste de ponta a ponta foi feito no Windows e
no Arch Linux. Mais detalhes em [As ferramentas em detalhe](#as-ferramentas-em-detalhe).

## Seus dados e a rede

- **O vault é Markdown puro no seu próprio repositório git.** Fora dele ficam só os índices de cada
  máquina, ao lado da sua configuração, e eles são refeitos a partir das notas em cerca de um segundo.
- **Sem telemetria.** Nenhum hook se conecta a um servidor nosso, e nada procura atualizações por conta
  própria.
- **O que usa a rede:** `git pull` e o envio dos registros, para o remoto do seu vault; `fetch`, quando
  você ou o agente roda; `update --plan`, quando você roda; e as notas escritas depois de uma sessão, com a
  CLI e a conta do seu próprio agente.
- **O que nunca é lido:** as credenciais dos seus agentes. O knowledge roda a CLI do agente e deixa que
  ela mesma faça o login.

A lista completa, e quais endereços o `fetch` recusa: [docs/security.md](../docs/security.md).

## Comandos do dia a dia

Na maior parte das vezes, quem roda é o agente. Estes seis vale a pena você conhecer também:

| Comando | Para que serve |
|---|---|
| `knowledge find "<question>"` | O que eu escrevi ou decidi sobre isso? |
| `knowledge graph <note> <note>` | Como estas duas notas se ligam? |
| `knowledge doctor --pretty` | Está tudo funcionando? É o primeiro lugar para olhar quando algo parece estranho |
| `knowledge update --plan` | Saiu uma versão nova? Como eu instalo? |
| `/knowledge new <kind>` | Numa sessão: escreve uma nota, uma decisão ou um plano no vault |
| `/knowledge-interview` | Numa sessão: aprofunda quem você é e quais são as suas regras |

## Deixe do seu jeito

A instalação deixa um vault pequeno que já conhece você e cresce a cada sessão.

### Sua primeira sessão num vault novo

- **Conte mais sobre você.** `/knowledge-interview` pergunta, um assunto por vez, o que ainda está em
  branco. Ou abra `00-Meta/Identity.md` e escreva.
- **Mude suas regras.** Edite `00-Meta/Hard-Rules.md` e depois rode `knowledge rules lock`.
  `knowledge rules packs` mostra os grupos de regras que você ainda pode acrescentar.
- **Anote as perguntas que o vault sempre tem que saber responder,** em `00-Meta/retrieval-cases.json`. O
  `knowledge doctor` faz todas elas a cada vez, então você fica sabendo quando uma nota deixa de ser
  encontrada.
- **Abra o vault no Obsidian, se quiser.** Ele mostra as notas como páginas ligadas e num grafo. Nada aqui
  depende dele.

## Como funciona

Um único binário nativo, `knowledge`, atende todos os hooks. Nenhum deles inicia um runtime de JavaScript,
e o índice do vault é um só arquivo SQLite por máquina.

- **No começo da sessão**, quem você é e as suas regras são carregados por inteiro, o vault recebe um pull
  e qualquer regra alterada sem passar pelo `rules lock` volta ao que era.
- **Cada prompt** recebe os nomes das notas que respondem a ele, com o melhor trecho de cada uma
  (~21,0 ms).
- **Cada chamada de ferramenta** passa antes pelo guard (~3,0 ms). Se esbarrar numa regra, a resposta é
  `deny` ou `ask`, com o id da regra.
- **No fim da sessão**, a nota do dia, as notas dos commits e as decisões são escritas, e só esses
  registros são enviados.
- **Quando precisar:** `knowledge find` busca nas notas, na documentação dos repositórios e nas saídas
  guardadas, e `knowledge graph` mostra como as notas se ligam. `find --code` e `graph --code` dizem onde
  um símbolo é definido e quem o usa. `keep` e `fetch` guardam saídas longas e páginas da web para você
  buscar nelas depois.
- **`knowledge doctor`** confere tudo de uma vez: o índice, as perguntas que o vault sempre tem que saber
  responder, os links, os registros e as regras. Se ele não disser nada no começo da sessão, está tudo
  bem.

O que cada hook escreve, e quando: `template/00-Meta/Hook-Lifecycle.md`. Todos os comandos, com saídas
reais: [docs/verbs.md](../docs/verbs.md).

### As regras e o guard

`00-Meta/Hard-Rules.md` é sempre uma nota só, carregada por inteiro. Cada seção `##` é um grupo de regras.
Cada regra é um item de lista que começa com uma linha em negrito, e é dessa linha que sai o id dela. O que
não cabe no texto fica em `00-Meta/rules.lock` (JSON, acompanhado pelo git): o grupo de cada regra, o tipo,
onde ela é aplicada, o hash do texto completo e os guards. Nada é acrescentado ao texto que o agente
recebe. Depois de editar a nota, rode `knowledge rules lock` ou deixe o agente rodar: o guard pergunta a
você antes.

- **O guard** (`hook pre-tool`, no evento que vem antes de cada chamada de shell, edição ou MCP) separa a
  linha de shell em partes e palavras e responde `deny` ou `ask` com o id da regra. Ele lê apenas o
  `rules.lock`. Quando permite, não mostra nada. Se o lock não existir ou estiver corrompido, também
  permite, mas deixa uma linha no stderr.
- **O backstop**, a última barreira, é o `githooks/pre-commit`. Ele roda o hook do próprio repositório,
  depois o gitleaks e por fim o `rules check --staged`, que barra um commit com um arquivo proibido por um
  guard (como `package-lock.json`) ou com um Hard-Rules diferente do lock. O `setup` instala isso no vault,
  no checkout deste repositório e em cada checkout citado numa página de `10-Repos`.
- **A restauração.** No começo de cada sessão roda o `rules check --restore`. Se uma regra estiver
  diferente do lock e o `HEAD` estiver de acordo com ele, a regra volta a ser como está no `HEAD`, e uma
  linha avisa. Se o `HEAD` também estiver diferente, o doctor mostra FAIL até você rodar `rules lock` ou
  desfazer a mudança.

**O que ele não consegue impedir.** Um agente que roda código com o seu usuário pode mudar qualquer arquivo
que você possa mudar. O guard pede a sua permissão para as formas diretas: um Edit, `sed -i`, um redirecionamento,
`Set-Content`. O que ele não consegue avaliar é um comando embrulhado em outra coisa (o `-e` de um
interpretador, uma substituição, um escape). Isso é pego depois, pela restauração da sessão seguinte e pelo
doctor.

## Por que não basta um arquivo de memória

Um arquivo de memória funciona até o agente esquecer de ler, ou ler a cópia de outra pasta: a própria
memória do Claude Code é separada por diretório de trabalho. Cada ferramenta guarda a sua, então o que o
Codex aprendeu nunca chega ao Claude Code. E uma regra escrita num arquivo é só um conselho: nada detém a
chamada que passa por cima dela.

Aqui o hook roda mesmo que o agente não se lembre. Suas regras são carregadas por inteiro em toda sessão de
toda ferramenta, um guard faz valer as que um comando pode quebrar, e quem escreve os registros são os
hooks, não a boa vontade do agente. Um sistema assim não avisa quando falha, só fica em silêncio. Por isso
cada parte tem quem a vigie: `template/00-Meta/Why-This-Exists.md`.

## As ferramentas em detalhe

Na documentação, uma ferramenta dessas se chama *harness*. "Verificado" quer dizer testado numa sessão
real, numa instalação real: no Windows (2026-11-23) e no Arch (2026-11-25; Claude Code e OpenCode, porque o
Codex não está instalado lá). Além disso, o código que conecta cada uma roda no CI em instalações de
exemplo.

| Ferramenta | O que recebe | O que faz valer as regras | Situação |
|---|---|---|---|
| Claude Code | Identity e Hard-Rules por inteiro, importados no `~/.claude/CLAUDE.md`; os hooks do plugin em nove eventos; `/knowledge`; o mapa do código (`knowledge find --code`, `graph --code`) | O guard no `PreToolUse` (chamadas de shell, edição e MCP), com deny e ask; a restauração no começo da sessão; o backstop de pre-commit | Verificado |
| Codex CLI | O mesmo texto, escrito por inteiro no `~/.codex/AGENTS.md`; os hooks do plugin em oito eventos, presos à versão do binário; `/knowledge` por `~/.agents/skills`; `knowledge` por MCP, com o mapa do código | O guard no `PreToolUse` (`Bash`, `apply_patch`, chamadas MCP), só deny: uma regra ask vira deny, porque o Codex não consegue perguntar; os hooks só rodam depois que você os revisa; restauração e backstop | Verificado |
| OpenCode | O mesmo texto, no `~/.config/opencode/AGENTS.md`; um plugin que serve de ponte em oito eventos, sete dos quais rodam o binário; `/knowledge` | O guard no `execute.before` (`shell`, `edit`, `write`, `patch`), só deny; restauração e backstop | Verificado; os eventos de compactar e apagar uma sessão só acontecem no app interativo e não puderam ser testados |
| App do Claude, chat | `knowledge mcp`: `find`, `graph`, `read` e `note`, que pergunta antes de escrever | Nada: não há shell nem hooks, então não há chamadas para vigiar | Verificado |
| Codex no app do ChatGPT | Os hooks do plugin do Codex, depois que você os aprova na CLI | Como no Codex; hooks ainda não aprovados são pulados sem aviso | Pronto, não verificado |
| Qualquer outra (`generic`) | O mesmo texto num arquivo que você indicar, `knowledge find` e `graph`, e `knowledge note` para escrever no vault | Nada durante a execução: as regras são só texto. O backstop de pre-commit continua rodando em cada clone que o `setup` preparou | Pronto, não verificado |

Como acrescentar uma ferramenta: [docs/architecture.md](../docs/architecture.md#harnesses).

## Todos os comandos

Todos são comandos de um único binário, o `knowledge`. `knowledge <verb> --help` explica como, quando e por
que usar cada um, e não executa nada. Todas as opções, com saídas reais:
[docs/verbs.md](../docs/verbs.md).

| Comando | Quando usar | Por quê |
|---|---|---|
| `find <query>` | você quer saber o que o vault diz sobre um assunto e os MOCs não resolveram; `--captures`, `--repo` e `--code` buscam em saídas guardadas, documentação de repositórios e símbolos | uma chamada traz a nota e o trecho que interessa, sem carregar arquivos inteiros no contexto |
| `graph <note> [<note>]` | você quer saber como duas notas se ligam ou quem usa um símbolo (`--code`) | ~25 ms a partir do índice, sem ler nenhum arquivo |
| `grep <regex> [<path>]` | você procura um texto num checkout ou numa pasta; `--glob`, `--context`, `--count`, `--files` e `--json` ajustam o resultado | só olha os arquivos que o git acompanha, então nada de `target/` ou `node_modules/`; no máximo 200 linhas, e diz o que ficou de fora |
| `files <glob> [<path>]` | você procura arquivos pelo nome; `--size` e `--mtime` acrescentam uma coluna cada | os mesmos arquivos que o `grep` olha, em ordem e sem iniciar o git |
| `size [<path>]` | você quer saber o tamanho de uma pasta ou quantas linhas os arquivos têm; `--each` dá uma linha por caminho e `--bytes` pula a contagem de linhas | bytes, arquivos e linhas do que o `grep` olha, sem `target/` na soma |
| `time -- <program>` | você quer saber quanto tempo um comando leva; `--vs <program>` mede outro, alternando os dois | roda o comando 11 vezes e o inicia direto, sem o tempo que um shell acrescenta |
| `keep <label> --q <query>` | a saída de um comando passa de ~2.000 caracteres e você precisa de uma parte | só as seções que interessam chegam ao contexto; no resto você pode buscar depois |
| `fetch <url> --q <query>` | você vai ler uma página e já tem o endereço | Markdown cortado para a sua pergunta; endereços privados são recusados |
| `code index` · `code duplicate` | você quer atualizar todos os mapas de código de uma vez, ou procurar cópias num commit de monorepo | os símbolos são encontrados sem gastar tokens; uma cópia é pega antes de virar duas coisas para manter |
| `index` | as notas mudaram fora de uma sessão, ou o `find` não acha uma nota que você sabe que existe | todas as buscas usam este índice; se ele estiver atrasado, responde com texto velho |
| `inject <text>` | um prompt trouxe notas que não tinham nada a ver | faz à mão o mesmo que o hook de cada prompt |
| `events <transcript>` | você está revendo o que foi decidido numa sessão passada | só os turnos que importam, não um transcript de vários megabytes |
| `note log` · `note decision` | sua ferramenta não roda hooks, ou uma decisão escapou | escreve o mesmo que os hooks escreveriam |
| `ledger list` · `ledger promote` | o começo da sessão avisa que há decisões esperando | o que foi capturado vira um registro de decisão ou é descartado |
| `doctor` | é o primeiro passo quando algo parece estranho; também depois de instalar ou atualizar | o único lugar que diz qual parte ficou em silêncio |
| `rules packs` · `add` · `lock` · `check` · `guard add` | seu trabalho mudou e outro grupo de regras passou a servir, você editou o Hard-Rules, a verificação das regras falhou, ou uma regra precisa valer de verdade | uma regra num arquivo é um conselho; um guard em cada chamada faz com que ela valha |
| `setup --plan` · `--apply <id>` | uma máquina ou ferramenta nova, uma atualização, uma mudança nas regras | nada é escrito antes de você ler o plano |
| `update --plan` | você quer ver se saiu uma versão nova | sem telemetria e sem atualização automática |
| `config [<key>]` | um script precisa do caminho do vault, ou um hook usa a pasta errada | uma só fonte por máquina, sem caminhos escritos à mão |
| `records` | a verificação `auth` do doctor aponta uma falha; normalmente quem roda são os hooks | os registros chegam à sua outra máquina; os seus próprios commits esperam o seu sim |
| `flush` · `compile` | aparece o aviso de flush, ou falta a nota de um dia; normalmente quem roda são os hooks | uma sessão sem flush nunca é lembrada |
| `post-bash --backfill <since>` | você fez commits num terminal, sem agente | o motivo de cada commit fica no vault |
| `hubs` | ainda não dá para chegar a uma nota nova a partir de `00-MOC-Root` | essas páginas são geradas a partir das pastas, nunca à mão |
| `usage` | você quer saber quanto custou um mês, por projeto ou por janelas de 5 horas | lido dos transcripts da sua máquina, sem enviar nada a lugar nenhum |
| `mcp` | um app fala MCP mas não roda hooks; o `setup` faz o registro | o mesmo índice e o mesmo mapa do código para apps sem shell |
| `hook <event>` | nunca à mão: o `setup` conecta cada ferramenta a ele | um só binário atende todas as ferramentas no mesmo vault |
| `--version` | depois de instalar ou atualizar, e ao relatar um erro | diz também se a busca (SQLite FTS5) funciona |

## Instalação manual

A mesma instalação, sem agente. Você precisa do `git`, do `gitleaks` e da ferramenta que usa, como o Claude
Code (`claude`). Depois do clone, ponha os dois binários da sua plataforma, `knowledge` e
`knowledge-code`, em `~/.local/bin`: cada versão tem um
pacote compactado e assinado, e [docs/verify.md](../docs/verify.md) mostra como conferi-lo antes de extrair
(a CLI do GitHub, `gh`, é para o registro de build). Então o `setup` mostra o que faria, e faz:

```bash
git -c advice.detachedHead=false clone --branch v0.14.0-rc.4 https://github.com/atlasatakahraman/knowledge ~/dev/knowledge
knowledge setup --plan
knowledge setup --apply <id>
```

Não há pacote para a sua plataforma? Rode `cargo install --path . --locked` dentro de
`~/dev/knowledge`: compila os dois binários a partir do código-fonte em dois ou três minutos, com a
toolchain do Rust (`rustup`), que pega a versão do Rust do clone.

`--plan` não escreve nada. Ele lista cada arquivo que criaria ou mudaria, primeiro para o Claude Code e
depois para as outras ferramentas que encontrar, e a última linha é o id do plano. `--apply <id>` se recusa
se alguma coisa mudou nesse meio-tempo; se não, aplica exatamente aquele plano. O vault novo fica em
`~/knowledge`, mas você também pode usar uma pasta que já tem. Opções, Windows e cada passo por escrito:
[docs/install.md](../docs/install.md).

## Documentação

Todas estas páginas estão em inglês: [instalar](../docs/install.md) ·
[conferir uma versão](../docs/verify.md) · [atualizar](../docs/update.md) ·
[remover](../docs/remove.md) · [todos os comandos](../docs/verbs.md) ·
[segurança](../docs/security.md) · [resolver problemas](../docs/troubleshooting.md) ·
[benchmark](../docs/benchmark.md) · [arquitetura](../docs/architecture.md) ·
[publicar uma versão](../docs/release.md), para quem mantém o projeto.

## Contribuir

Como o código está organizado, os crates, a configuração de cada máquina, a sincronização e o CI:
[docs/architecture.md](../docs/architecture.md). Como trabalhar neste repositório:
[AGENTS.md](../AGENTS.md), segunda parte. Os dois estão em inglês.

## Ferramentas de terceiros

São instaladas da própria origem; nenhuma cópia fica aqui:

- [gitleaks](https://github.com/gitleaks/gitleaks), MIT. Examina cada commit (`githooks/pre-commit`) e os
  registros antes do envio. Sem ele, nenhum commit é feito.

As fontes usadas nas imagens (Newsreader, Hanken Grotesk, JetBrains Mono) são SIL OFL 1.1, e os ícones são
do [Lucide](https://lucide.dev) (ISC).

## Licença

MIT, no arquivo `LICENSE`. As ferramentas de terceiros acima mantêm as próprias licenças.

As versões até a 0.4.0 foram publicadas sob GPL-3.0-only e continuam disponíveis com essa licença. Desde a
0.5.0 o projeto não aceita nenhuma dependência GPL, e assim a licença MIT vale para tudo.

---

Esta página é uma tradução do [README.md](../README.md). Se houver diferença, vale a versão em inglês.
