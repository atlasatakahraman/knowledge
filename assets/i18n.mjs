// The words the README's images carry, in each language they are drawn in. build.ts draws one file
// per language: the unsuffixed names are English, for README.md, and <name>-<id> is for
// i18n/README.<id>.md. README.md and English are the reference; the others are translations of it.
//
// read: what a language's button in the language row says.
// tags: the browser language tags that light the button, as SVG systemLanguage matches them. A
// browser's bare "pt" matches "pt-BR" here, but its "pt-BR" does not match a bare "pt", so the
// common regions are listed. English has none: its button never lights up.
// Hero markup: _…_ is underlined, `…` is a code chip. "prompt hook", "guard" and "knowledge find"
// are the engine's own names and stay as they are in every language.

export const LANGS = [
  {
    id: "tr", name: "Türkçe", read: "Türkçe oku", tags: "tr,tr-TR", dec: ",",
    kicker: "KNOWLEDGE NEDEN VAR",
    rows: [
      ["Ajanlar seni _unutur_.", "Kim olduğun ve nasıl çalıştığın her oturumda önce, eksiksiz yüklenir."],
      ["Kurallarını _yok sayarlar_.", "Her tool call'da bir guard, yasakladığın şeyi reddeder: `git push` senin onayını bekler."],
      ["_Kimse_ not almaz.", "Oturumlar, commit'ler ve kararlar kendiliğinden kaydedilir."],
      ["Her aracın kendi _hafızası_ var.", "Claude Code, Codex, OpenCode ve Claude Desktop tek bir hafızayı paylaşır; her oturumla büyür."],
    ],
    foot: "Düz Markdown, gizli, senin.",
    pills: { harnesses: "ajanlar", claudeApp: "Claude Desktop", platforms: "platformlar", tokens: "token", lower: "grep'ten %83 düşük", stars: "yıldız", latest: "sürüm" },
  },
  {
    id: "es", name: "Español", read: "Leer en español", tags: "es,es-ES,es-419,es-MX,es-AR,es-CO,es-CL,es-PE,es-VE,es-US", dec: ",",
    kicker: "POR QUÉ EXISTE KNOWLEDGE",
    rows: [
      ["Los agentes te _olvidan_.", "Quién eres y cómo trabajas se cargan primero, completos, en cada sesión."],
      ["_Ignoran_ tus reglas.", "Un guard en cada llamada a una herramienta rechaza lo que descartaste: `git push` espera tu sí."],
      ["_Nadie_ lo apunta.", "Las sesiones, los commits y las decisiones se registran solos."],
      ["Cada herramienta guarda su propia _memoria_.", "Claude Code, Codex, OpenCode y la app de Claude comparten una sola memoria, y crece con cada sesión."],
    ],
    foot: "Markdown simple, privado, tuyo.",
    pills: { harnesses: "agentes", claudeApp: "App de Claude", platforms: "plataformas", tokens: "tokens", lower: "83 % menos que grep", stars: "estrellas", latest: "versión" },
  },
  {
    id: "pt", name: "Português", read: "Ler em português", tags: "pt,pt-BR,pt-PT", dec: ",",
    kicker: "POR QUE O KNOWLEDGE EXISTE",
    rows: [
      ["Os agentes _esquecem_ você.", "Quem você é e como você trabalha carregam primeiro, inteiros, em toda sessão."],
      ["Eles _ignoram_ suas regras.", "Um guard em cada chamada de ferramenta nega o que você descartou: `git push` espera o seu sim."],
      ["_Ninguém_ anota nada.", "Sessões, commits e decisões se registram sozinhos."],
      ["Cada ferramenta tem sua própria _memória_.", "Claude Code, Codex, OpenCode e o app do Claude compartilham uma só memória, e ela cresce a cada sessão."],
    ],
    foot: "Markdown puro, privado, seu.",
    pills: { harnesses: "agentes", claudeApp: "App do Claude", platforms: "plataformas", tokens: "tokens", lower: "83% menos que grep", stars: "estrelas", latest: "versão" },
  },
  {
    id: "fr", name: "Français", read: "Lire en français", tags: "fr,fr-FR,fr-CA,fr-BE,fr-CH", dec: ",",
    kicker: "POURQUOI KNOWLEDGE EXISTE",
    rows: [
      ["Les agents vous _oublient_.", "Qui vous êtes et votre façon de travailler se chargent d’abord, en entier, à chaque session."],
      ["Ils _ignorent_ vos règles.", "Un guard sur chaque appel d’outil refuse ce que vous avez exclu : `git push` attend votre oui."],
      ["_Personne_ ne note rien.", "Les sessions, les commits et les décisions s’enregistrent d’eux-mêmes."],
      ["Chaque outil garde sa propre _mémoire_.", "Claude Code, Codex, OpenCode et l’app Claude partagent une seule mémoire, qui grandit à chaque session."],
    ],
    foot: "Du Markdown simple, privé, à vous.",
    pills: { harnesses: "agents", claudeApp: "App Claude", platforms: "plateformes", tokens: "tokens", lower: "83 % de moins que grep", stars: "étoiles", latest: "version" },
  },
  {
    id: "de", name: "Deutsch", read: "Auf Deutsch lesen", tags: "de,de-DE,de-AT,de-CH", dec: ",",
    kicker: "WARUM ES KNOWLEDGE GIBT",
    rows: [
      ["Agenten _vergessen_ dich.", "Wer du bist und wie du arbeitest, lädt zuerst, vollständig, in jeder Sitzung."],
      ["Sie _ignorieren_ deine Regeln.", "Ein Guard bei jedem Tool-Aufruf verweigert, was du ausgeschlossen hast: `git push` wartet auf dein Ja."],
      ["_Niemand_ schreibt es auf.", "Sitzungen, Commits und Entscheidungen zeichnen sich selbst auf."],
      ["Jedes Tool hat sein eigenes _Gedächtnis_.", "Claude Code, Codex, OpenCode und die Claude-App teilen ein Gedächtnis, und es wächst mit jeder Sitzung."],
    ],
    foot: "Reines Markdown, privat, deins.",
    pills: { harnesses: "Agenten", claudeApp: "Claude-App", platforms: "Plattformen", tokens: "Tokens", lower: "83 % weniger als grep", stars: "Sterne", latest: "Version" },
  },
  {
    id: "en", name: "English", read: "Read in English", tags: "", dec: ".",
    kicker: "WHY KNOWLEDGE EXISTS",
    rows: [
      ["Agents _forget_ you.", "Who you are and how you work load first, whole, in every session."],
      ["They _ignore_ your rules.", "A guard on every tool call denies what you ruled out: `git push` waits for your yes."],
      ["_Nobody_ writes it down.", "Sessions, commits and decisions record themselves."],
      ["Each tool keeps its own _memory_.", "Claude Code, Codex, OpenCode and the Claude App share one memory, and it grows with every session."],
    ],
    foot: "Plain Markdown, private, yours.",
    pills: { harnesses: "harnesses", claudeApp: "Claude App", platforms: "platforms", tokens: "tokens", lower: "83% lower than grep", stars: "stars", latest: "latest" },
  },
];
