// The website: one static page per README, built with bun's built-ins only, so CI installs nothing.
//
//   bun --bun assets/site.ts           builds site/ (gitignored) from README.md and i18n/README.*.md
//   bun --bun assets/site.ts --check   checks the built site/, prints each result, exits 1 on a failure
//
// The text is the README's as GitHub shows it. Heading ids are made GitHub's way (bun's own drop every
// letter outside ASCII), links to other files go to GitHub, links between READMEs go to their page,
// and the pictures and fonts are served by the site itself. Two things stay on GitHub only: the notes
// for the README's editors (HTML comments) and the live pills, drawn daily on the `badges` branch.
// The launch video is a bare user-attachments line, which GitHub plays itself; here it becomes the
// site's own <video>, the file fetched once into the gitignored assets/video/*.mp4 and checked by hash.
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, posix } from "node:path";

const ROOT = join(import.meta.dir, "..");
const OUT = join(ROOT, "site");
const GH = "https://github.com/atlasatakahraman/knowledge";
const SITE = "https://atlasatakahraman.github.io/knowledge/";
const langs = ["en", "tr", "es", "pt", "fr", "de"] as const;
type Lang = (typeof langs)[number];
const src = (l: Lang) => (l === "en" ? "README.md" : `i18n/README.${l}.md`);
const dirOf = (l: Lang) => (l === "en" ? "" : `${l}/`);

// The site's own words, approved word for word (Stage 6.2). French puts a no-break space before a colon.
const words: Record<Lang, { skip: string; github: string; text: string; fonts: string; and: string; each: string }> = {
  en: { skip: "Skip to the text", github: "On GitHub", text: "Text and code: MIT.", fonts: "Fonts:", and: "and", each: "each under the SIL Open Font License 1.1." },
  tr: { skip: "Metne geç", github: "GitHub'da", text: "Metin ve kod: MIT.", fonts: "Yazı tipleri:", and: "ve", each: "her biri SIL Open Font License 1.1 ile." },
  es: { skip: "Ir al texto", github: "En GitHub", text: "Texto y código: MIT.", fonts: "Tipografías:", and: "y", each: "cada una con la SIL Open Font License 1.1." },
  pt: { skip: "Ir para o texto", github: "No GitHub", text: "Texto e código: MIT.", fonts: "Fontes:", and: "e", each: "cada uma sob a SIL Open Font License 1.1." },
  fr: { skip: "Aller au texte", github: "Sur GitHub", text: "Texte et code : MIT.", fonts: "Polices :", and: "et", each: "chacune sous la SIL Open Font License 1.1." },
  de: { skip: "Zum Text springen", github: "Auf GitHub", text: "Text und Code: MIT.", fonts: "Schriften:", and: "und", each: "jeweils unter der SIL Open Font License 1.1." },
};

// assets/fonts/README.md names each file's source and hash. The italic face has no preload: only
// the few italic words need it, and they show in the fallback until it arrives.
const FONTS = "assets/fonts";
const fonts = [
  { file: "newsreader/Newsreader[opsz,wght].woff2", family: "Newsreader", style: "normal", weight: "200 800", preload: true },
  { file: "hanken-grotesk/HankenGrotesk[wght].woff2", family: "Hanken Grotesk", style: "normal", weight: "100 900", preload: true },
  { file: "hanken-grotesk/HankenGrotesk-Italic[wght].woff2", family: "Hanken Grotesk", style: "italic", weight: "100 900", preload: false },
  { file: "jetbrains-mono/JetBrainsMono-Regular.woff2", family: "JetBrains Mono", style: "normal", weight: "400", preload: true },
];
const licences = ["newsreader", "hanken-grotesk", "jetbrains-mono"].map((d) => `${FONTS}/${d}/OFL.txt`);

// The one script, the same on every page so one hash allows it. A clicked language is kept and always
// wins. Only `/` (the page marked data-pick) chooses: the kept language, else the first of the
// browser's languages the site has, else English. A link to /tr/ always opens Turkish.
const SCRIPT = `
const langs = ["en", "tr", "es", "pt", "fr", "de"];
addEventListener("click", (e) => {
  const a = e.target.closest?.("a[hreflang]");
  if (a) try { localStorage.setItem("lang", a.hreflang); } catch {}
});
if (document.documentElement.dataset.pick !== undefined) {
  let kept = null;
  try { kept = localStorage.getItem("lang"); } catch {}
  const wanted = [kept, ...(navigator.languages || [navigator.language])].map((t) => String(t).toLowerCase().split("-")[0]);
  const lang = wanted.find((t) => langs.includes(t)) || "en";
  if (lang !== "en") location.replace(lang + "/");
}
const idle = new WeakMap(); let held = null;
const on = (el) => el.style.setProperty("--thumb-a", "1"), off = (el) => el.style.removeProperty("--thumb-a");
addEventListener("scroll", (e) => {
  const el = e.target === document ? document.documentElement : e.target;
  if (!(el instanceof Element)) return;
  on(el); clearTimeout(idle.get(el));
  idle.set(el, setTimeout(() => { idle.delete(el); if (held !== el) off(el); }, 600));
}, { capture: true, passive: true });
addEventListener("pointerdown", (e) => {
  for (let el = e.target; el instanceof Element; el = el.parentElement) {
    const r = el === document.documentElement ? { left: 0, top: 0 } : el.getBoundingClientRect();
    const x = e.clientX - r.left - el.clientLeft, y = e.clientY - r.top - el.clientTop;
    if ((el.scrollHeight > el.clientHeight && x >= el.clientWidth && y >= 0 && y < el.clientHeight) ||
        (el.scrollWidth > el.clientWidth && y >= el.clientHeight && x >= 0 && x < el.clientWidth)) { held = el; on(el); return; }
  }
}, { capture: true, passive: true });
const release = () => { if (held && !idle.has(held)) off(held); held = null; };
addEventListener("pointerup", release, true); addEventListener("blur", release);
addEventListener("pointermove", (e) => { if (held && !e.buttons) release(); }, { capture: true, passive: true });
`;
const sha256 = (s: string) => new Bun.CryptoHasher("sha256").update(s).digest("base64");
const CSP = `default-src 'none'; script-src 'sha256-${sha256(SCRIPT)}'; img-src 'self'; media-src 'self'; style-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'`;

const COMMENTS = /<!--[\s\S]*?-->\s*/g;
const PILLS = /<p align="center">\s*(?:<a [^>]*><picture>(?:(?!<\/picture>)[\s\S])*raw\.githubusercontent\.com[\s\S]*?<\/picture><\/a>\s*)+<\/p>\s*/g;
// LF whatever the checkout's line endings (core.autocrlf), so a Windows build matches the CI one byte for byte.
const readme = (l: Lang) => readFileSync(join(ROOT, src(l)), "utf8").replace(/\r\n?/g, "\n");
// The README as bun renders it (identical in text to GitHub's, Stage 6.0), less the two things that stay on GitHub.
const markdown = (l: Lang) =>
  Bun.markdown.html(readme(l), { headings: { ids: true } }).replace(COMMENTS, "").replace(PILLS, "").replace(VIDEO, (_, id: string) => {
    const v = videos[id];
    if (!v) throw new Error(`${src(l)}: a video the site has no entry for: ${id}`);
    const at = l === "en" ? v.name : `../${v.name}`; // relative to the README, as its pictures are
    return `<video class="launch" controls playsinline preload="metadata" width="1920" height="1080" poster="${at}.jpg" aria-label="${v.label}"><source src="${at}.mp4" type="video/mp4"></video>\n`;
  });

// A README's video: GitHub's id for the upload, the file's SHA-256 (the bytes GitHub serves), and the
// name it takes under assets/video/ (the .jpg poster is committed, the .mp4 is fetched by build()).
// The src is relative to the README, so render() points it at the site's copy like any picture.
const VIDEO = /<p>https:\/\/github\.com\/user-attachments\/assets\/([\da-f-]{36})<\/p>\n/g;
const videos: Record<string, { name: string; sha256: string; label: string }> = {
  "46e08999-0a29-434b-8e0b-6740268f231c": { name: "assets/video/launch-en", sha256: "e3976a986a555e1056ed3483e631caa073f46e297e7e58a84d633a5dcfc106b1", label: "knowledge launch video, 26 seconds" },
  "f3a16c3c-1549-4dd2-a877-9284a3ae946d": { name: "assets/video/launch-tr", sha256: "9daae644490e8dc2f50360860c297a1831b0089e911f937fb0af11954a5904a8", label: "knowledge tanıtım videosu, 26 saniye" },
};

const attr = (tag: string, name: string) => tag.match(new RegExp(`\\s${name}="([^"]*)"`))?.[1];
const decode = (s: string) =>
  s.replace(/&(#x[\da-f]+|#\d+|amp|lt|gt|quot|apos|nbsp);/gi, (_, e: string) =>
    e[0] === "#" ? String.fromCodePoint(e[1] === "x" || e[1] === "X" ? parseInt(e.slice(2), 16) : +e.slice(1))
      : ({ amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " " } as Record<string, string>)[e.toLowerCase()]!);
const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

// GitHub's heading ids: lowercase, keep letters, marks, numbers, connector punctuation, space and
// hyphen, spaces to hyphens; a repeat gets -1, -2.
const slugger = () => {
  const seen = new Map<string, number>();
  return (text: string) => {
    const base = text.toLowerCase().replace(/[^\p{L}\p{M}\p{N}\p{Pc} -]/gu, "").replace(/ /g, "-");
    const n = seen.get(base) ?? 0;
    seen.set(base, n + 1);
    return n ? `${base}-${n}` : base;
  };
};

// Each picture gets the size its SVG names, so nothing shifts as it loads and a jump lands where it
// points. A size the README gives (width="880", height="34") is kept and the other side follows the
// SVG's proportions; each <source> gets its own SVG's, which the browser uses when it picks that source.
const svgSize = (path: string) => {
  const tag = readFileSync(join(ROOT, path), "utf8").match(/<svg\b[^>]*>/)?.[0] ?? "";
  const w = Number(attr(tag, "width")), h = Number(attr(tag, "height"));
  if (!(w > 0 && h > 0)) throw new Error(`${path}: a picture the site serves must be an SVG that names its width and height`);
  return [w, h];
};
const sized = (html: string, here: string) =>
  html.replace(/<picture\b[^>]*>[\s\S]*?<\/picture>|<img\b[^>]*>/g, (block) => {
    const img = block.match(/<img\b[^>]*>/)![0];
    const W = Number(attr(img, "width")) || 0, H = Number(attr(img, "height")) || 0;
    return block.replace(/<(img|source)\b([^>]*?)\s*\/?>/g, (_, el: string, attrs: string) => {
      const [w, h] = svgSize(posix.join(here, attr(attrs, el === "img" ? "src" : "srcset")!));
      const [x, y] = W ? [W, Math.round((W * h) / w)] : H ? [Math.round((H * w) / h), H] : [w, h];
      return `<${el}${attrs.replace(/\s(?:width|height)="[^"]*"/g, "")} width="${x}" height="${y}">`;
    });
  });

function render(l: Lang) {
  const md = readme(l);
  const here = dirname(src(l)); // "." or "i18n"
  const up = l === "en" ? "" : "../";
  const slug = slugger();
  const assets = new Set<string>();
  let html = sized(markdown(l), here);
  html = html.replace(/<h([1-6]) id="[^"]*">([\s\S]*?)<\/h\1>/g, (_, n, inner: string) => `<h${n} id="${esc(slug(decode(inner.replace(/<[^>]+>/g, ""))))}">${inner}</h${n}>`);
  html = html.replace(/(href|src|srcset|poster)="([^"]*)"/g, (whole, name: string, url: string) => {
    if (/^[a-z][a-z\d+.-]*:|^#|^\/\//i.test(url)) return whole;
    const cut = url.indexOf("#"), hash = cut < 0 ? "" : url.slice(cut);
    const path = posix.normalize(posix.join(here, cut < 0 ? url : url.slice(0, cut)));
    if (name !== "href") {
      assets.add(path);
      return `${name}="${up}${path}"`;
    }
    const lang = (path === "README.md" ? "en" : path.match(/^i18n\/README\.(\w\w)\.md$/)?.[1]) as Lang | undefined;
    if (lang) return `href="${up + dirOf(lang) || "./"}${hash}" hreflang="${lang}"`;
    return `href="${GH}/blob/main/${path}${hash}"`;
  });
  const title = `knowledge: ${decode(md.match(/<b>([\s\S]*?)<\/b>/)?.[1] ?? "")}`;
  const description = decode((md.match(/<\/b><br>\s*([\s\S]*?)<\/p>/)?.[1] ?? "").replace(/\s+/g, " ").trim());
  const w = words[l];
  const licence = (name: string, dir: string) => `<a href="${up}${FONTS}/${dir}/OFL.txt">${name}</a>`;
  const page = `<!doctype html>
<html lang="${l}"${l === "en" ? " data-pick" : ""}>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="${CSP}">
<meta name="referrer" content="no-referrer">
<title>${esc(title)}</title>
<meta name="description" content="${esc(description)}">
<link rel="canonical" href="${SITE}${dirOf(l)}">
${langs.map((o) => `<link rel="alternate" hreflang="${o}" href="${SITE}${dirOf(o)}">`).join("\n")}
<link rel="alternate" hreflang="x-default" href="${SITE}">
${fonts.filter((f) => f.preload).map((f) => `<link rel="preload" href="${up}${FONTS}/${f.file}" as="font" type="font/woff2" crossorigin>`).join("\n")}
<link rel="stylesheet" href="${up}site.css">
<link rel="icon" href="${up}assets/logo-tile.svg" type="image/svg+xml">
<script>${SCRIPT}</script>
</head>
<body>
<a class="skip" href="#text">${w.skip}</a>
<header class="bar"><a class="mark" href="./"><img src="${up}assets/logo-tile.svg" alt="" width="22" height="22"><span>knowledge</span></a><a class="gh" href="${GH}">${w.github}</a></header>
<div class="sheet"><main id="text" class="doc">
${html}</main></div>
<footer><p>${w.text} ${w.fonts} ${licence("Newsreader", "newsreader")}, ${licence("Hanken Grotesk", "hanken-grotesk")} ${w.and} ${licence("JetBrains Mono", "jetbrains-mono")}, ${w.each}</p></footer>
</body>
</html>
`;
  return { page, assets };
}

// Design.md's tokens, light then dark; the canvas grid is drawn by gradients because the content
// policy allows no data: URI. The grid is pinned to the viewport (Design.md § Layout): a fixed
// layer, not background-attachment:fixed, which Chromium repaints on every scroll and iOS ignores.
// Its 2x2 mark is four 1px layers at alpha 255/110/110/60, stored solid over the canvas (43%, 24%).
// It fits the canvas as PhotoCraft's does: tiles start at the canvas's top-left, under the 38px bar,
// the mark sits at the tile's centre (10px in) and round() keeps whole tiles only, so every edge
// stays 10px or more clear and the leftover falls to the right and bottom.
// The sticky bar is 38px, so a jump lands 38 + 20px below the top.
// Scrollbars are Design.md's floating pill: a 4px text-faint pill in a 12px gutter, text-dim under
// the pointer, the accent while that one scroller scrolls or is dragged. SCRIPT only flips
// --thumb-a on the element; the registered property lets CSS fade it (a script writing a colour
// each frame blinks the bar). Inner scrollers reset it, so a page scroll never lights a code block.
// The page's track starts under the sticky bar, and the gutter beside the bar is painted as the
// bar, so the bar runs to the window edge; the bar's right padding gives the gutter back
// (100vw - 100%), keeping GitHub as far from the edge as the logo. Chromium draws the viewport's
// bar from <body>'s pseudo-elements when body matches one, so html::-webkit-scrollbar-* misses.
// Only the bar is styled; the scrolling stays the browser's own. No scrollbar-width or
// scrollbar-color outside the Firefox fallback: either one makes Chromium drop the pseudo-elements.
const CSS = `:root{color-scheme:light dark;
--canvas:#e6e1e3;--canvas-dot:#ccc8c9;--chrome:#f9f5f7;--card:#fffbfd;--card-border:#e2dedf;--field:#f5f1f3;--field-border:#dad5d7;--hover:#ece7e9;--separator:#e6e1e3;--text:#1d1619;--text-dim:#675f62;--text-faint:#9e9598;--accent:#dc1360}
@media (prefers-color-scheme:dark){:root{
--canvas:#110d0f;--canvas-dot:#312e2f;--chrome:#171315;--card:#1d191b;--card-border:#2b2729;--field:#262224;--field-border:#373335;--hover:#2f2b2d;--separator:#292627;--text:#f1ebed;--text-dim:#9c9598;--text-faint:#656062;--accent:#ff3a78}}
@property --thumb-a{syntax:"<number>";inherits:true;initial-value:0}
html{transition:--thumb-a 150ms ease-out}
html :is(pre,div,section,aside,nav,ul,ol,table){--thumb-a:0;transition:--thumb-a 150ms ease-out}
@media (prefers-reduced-motion:reduce){html,html :is(pre,div,section,aside,nav,ul,ol,table){transition:none}}
::-webkit-scrollbar{width:12px;height:12px;background:transparent}
::-webkit-scrollbar-track,::-webkit-scrollbar-corner{background:transparent}
::-webkit-scrollbar-button{display:none}
::-webkit-scrollbar-thumb{background:color-mix(in oklab,var(--accent) calc(var(--thumb-a)*100%),var(--text-faint));background-clip:padding-box;border:4px solid transparent;border-radius:999px;min-height:40px;min-width:40px}
::-webkit-scrollbar-thumb:hover,::-webkit-scrollbar-thumb:active{background-color:color-mix(in oklab,var(--accent) calc(var(--thumb-a)*100%),var(--text-dim))}
body::-webkit-scrollbar-track:vertical{margin-top:38px}
body::-webkit-scrollbar:vertical{background:linear-gradient(var(--chrome) 37px,var(--separator) 37px 38px,transparent 38px)}
@supports not selector(::-webkit-scrollbar){html,pre{scrollbar-width:thin;scrollbar-color:var(--text-faint) transparent}}
${fonts.map((f) => `@font-face{font-family:"${f.family}";src:url("${FONTS}/${f.file}") format("woff2");font-style:${f.style};font-weight:${f.weight};font-display:swap}`).join("\n")}
*,*::before,*::after{box-sizing:border-box}
html{scroll-padding-top:58px;-webkit-text-size-adjust:100%}
@media (prefers-reduced-motion:no-preference){html{scroll-behavior:smooth}a{transition:color 150ms ease-out,background-color 150ms ease-out}}
body{margin:0;font:400 16px/1.65 "Hanken Grotesk",system-ui,sans-serif;color:var(--text);background:var(--canvas)}
body::before{content:"";position:fixed;inset:38px 0 0 0;width:round(down,100%,22px);height:round(down,100% - 38px,22px);z-index:-1;pointer-events:none;--mid:color-mix(in srgb,var(--canvas-dot) 43%,var(--canvas));--low:color-mix(in srgb,var(--canvas-dot) 24%,var(--canvas));background:conic-gradient(at 1px 1px,#0000 75%,var(--canvas-dot) 0) 10px 10px/22px 22px,conic-gradient(at 1px 1px,#0000 75%,var(--mid) 0) 11px 10px/22px 22px,conic-gradient(at 1px 1px,#0000 75%,var(--mid) 0) 10px 11px/22px 22px,conic-gradient(at 1px 1px,#0000 75%,var(--low) 0) 11px 11px/22px 22px}
a{color:var(--accent);text-underline-offset:3px;text-decoration-thickness:1px}
a:hover{text-decoration-thickness:2px}
:focus-visible{outline:2px solid var(--accent);outline-offset:2px;border-radius:6px}
.skip{position:absolute;left:12px;top:-60px;background:var(--card);color:var(--text);padding:8px 12px;border:1px solid var(--card-border);border-radius:6px;z-index:9}
.skip:focus{top:8px}
header.bar{position:sticky;top:0;z-index:5;height:38px;display:flex;align-items:center;gap:16px;padding:0 max(0px,calc(16px - (100vw - 100%))) 0 16px;background:var(--chrome);border-bottom:1px solid var(--separator);font-size:14px;font-weight:500}
header.bar .mark{display:flex;align-items:center;gap:8px;color:var(--text);text-decoration:none;font-weight:600;font-size:15px}
header.bar .gh{margin-left:auto;color:var(--text-dim);text-decoration:none;padding:3px 7px;border-radius:6px;line-height:20px}
header.bar .gh:hover{background:var(--hover);color:var(--text)}
.sheet{max-width:960px;margin:24px auto;background:var(--card);border:1px solid var(--card-border);border-radius:12px}
.doc{display:block;max-width:880px;margin:0 auto;padding:40px 40px 48px}
h1,h2,h3{font-family:Newsreader,Georgia,serif;font-weight:400;font-optical-sizing:auto;letter-spacing:-.02em;line-height:1.2;margin:2em 0 .6em}
h2{font-size:28px;padding-top:.4em;border-top:1px solid var(--separator)}
h3{font-size:22px}
p,ul,ol,table,pre{margin:0 0 1em}
ul{list-style:none;padding-left:22px}
ul>li{position:relative}
ul>li::before{content:"";position:absolute;left:-16px;top:.8em;width:8px;height:1.5px;background:var(--text-dim)}
ol{padding-left:24px}
li{margin:.3em 0}
li::marker{color:var(--text-dim)}
img{max-width:100%;height:auto}
video.launch{display:block;width:100%;height:auto;margin:24px 0;border-radius:12px;background:#1d1b1c}
p[align=center]{text-align:center}
p[align=center] picture,p[align=center] a{display:inline-block;margin:2px 1px}
code{font-family:"JetBrains Mono",ui-monospace,monospace;font-size:14px;background:var(--field);border-radius:4px;padding:.1em .35em}
pre{background:var(--field);border:1px solid var(--card-border);border-radius:6px;padding:12px 14px;overflow-x:auto;line-height:1.55}
pre code{background:none;padding:0;font-size:13.5px}
table{display:block;overflow-x:auto;border-collapse:collapse;font-size:15px;max-width:100%}
th,td{text-align:left;vertical-align:top;padding:7px 12px;border-bottom:1px solid var(--separator)}
th{font-weight:500;color:var(--text-dim);font-size:13px;border-bottom-color:var(--field-border)}
strong,b{font-weight:600}
hr{border:0;border-top:1px solid var(--separator)}
footer{max-width:880px;margin:0 auto;padding:20px 24px 40px;font-size:13px;color:var(--text-dim);border-top:1px solid var(--separator)}
footer a{color:var(--text-dim)}
@media (max-width:600px){
header.bar{gap:8px;padding:0 max(0px,calc(8px - (100vw - 100%))) 0 8px}header.bar .mark span{display:none}
.sheet{margin:0;border:0;border-radius:0}.doc{padding:20px 16px 40px}
h2{font-size:24px}footer{padding:20px 16px 40px}
}
`;

// A video the cache lacks, or holds with other bytes, is fetched from GitHub and must match its pinned hash.
async function fetchVideos() {
  const hex = (b: Uint8Array) => new Bun.CryptoHasher("sha256").update(b).digest("hex");
  for (const [id, v] of Object.entries(videos)) {
    const path = join(ROOT, `${v.name}.mp4`);
    if (existsSync(path) && hex(readFileSync(path)) === v.sha256) continue;
    const res = await fetch(`https://github.com/user-attachments/assets/${id}`, { signal: AbortSignal.timeout(60_000) });
    if (!res.ok) throw new Error(`${v.name}.mp4: GitHub answered ${res.status}`);
    const bytes = new Uint8Array(await res.arrayBuffer());
    if (hex(bytes) !== v.sha256) throw new Error(`${v.name}.mp4: the fetched bytes do not match the pinned SHA-256`);
    writeFileSync(path, bytes);
  }
}

async function build() {
  await fetchVideos();
  rmSync(OUT, { recursive: true, force: true });
  const files = new Set(["assets/logo-tile.svg", ...fonts.map((f) => `${FONTS}/${f.file}`), ...licences]);
  for (const l of langs) {
    const { page, assets } = render(l);
    mkdirSync(join(OUT, dirOf(l)), { recursive: true });
    writeFileSync(join(OUT, dirOf(l), "index.html"), page);
    for (const a of assets) files.add(a);
  }
  for (const f of files) cpSync(join(ROOT, f), join(OUT, f));
  writeFileSync(join(OUT, "site.css"), CSS);
  console.log(`site/: ${langs.length} pages, ${files.size} files beside them`);
}

// ---- the check (Stage 6.4) ----

const BAR = 700_000; // a first visit, bytes over the wire: text gzipped, woff2 as it is (C43)
const envs = [
  { name: "light, 1366px", dark: false, width: 1366 },
  { name: "dark, 1366px", dark: true, width: 1366 },
  { name: "light, 375px", dark: false, width: 375 },
  { name: "dark, 375px", dark: true, width: 375 },
];
const matches = (media: string, env: (typeof envs)[number]) =>
  media.split(/\s+and\s+/).every((q) => {
    let m: RegExpMatchArray | null;
    if ((m = q.match(/^\(prefers-color-scheme:\s*(dark|light)\)$/))) return (m[1] === "dark") === env.dark;
    if ((m = q.match(/^\(max-width:\s*(\d+)px\)$/))) return env.width <= +m[1]!;
    if ((m = q.match(/^\(min-width:\s*(\d+)px\)$/))) return env.width >= +m[1]!;
    throw new Error(`a media query the check cannot read: ${media}`);
  });
// Visible words: text and each picture's alt, scripts and tags removed, whitespace collapsed.
const visible = (html: string) =>
  decode(html.replace(/<script[\s\S]*?<\/script>/g, " ").replace(/<img\b[^>]*>/g, (t) => ` ${attr(t, "alt") ?? ""} `).replace(/<[^>]+>/g, " "))
    .split(/\s+/).filter(Boolean).join(" ");

// Runs the page's own script against a stand-in browser.
function runScript(script: string, o: { languages: string[]; kept?: string; pick?: boolean; blocked?: boolean }) {
  let went: string | null = null, stored = o.kept ?? null, onClick: (e: unknown) => void = () => {};
  const storage = {
    getItem: () => { if (o.blocked) throw new Error("storage blocked"); return stored; },
    setItem: (_k: string, v: string) => { if (o.blocked) throw new Error("storage blocked"); stored = v; },
  };
  new Function("document", "navigator", "localStorage", "location", "addEventListener", script)(
    { documentElement: { dataset: o.pick === false ? {} : { pick: "" } } },
    { languages: o.languages },
    storage,
    { replace: (u: string) => { went = u; } },
    // The page also listens for scroll and pointer events (the scrollbar accent); only the click is checked here.
    (type: string, h: typeof onClick) => { if (type === "click") onClick = h; },
  );
  const click = (hreflang: string) => (onClick({ target: { closest: () => ({ hreflang }) } }), stored);
  return { went, click };
}

function check() {
  let fails = 0;
  const result = (ok: boolean, what: string) => { console.log(`${ok ? "PASS" : "FAIL"}  ${what}`); if (!ok) fails++; };
  const pages = langs.map((l) => ({ l, dir: dirOf(l).replace(/\/$/, ""), html: readFileSync(join(OUT, dirOf(l), "index.html"), "utf8") }));
  const css = readFileSync(join(OUT, "site.css"), "utf8");
  const ids = new Map(pages.map((p) => [p.l, new Set([...p.html.matchAll(/\sid="([^"]*)"/g)].map((m) => decode(m[1]!)))]));
  const external = /^[a-z][a-z\d+.-]*:|^\/\//i;

  // 1. Every request stays on the site; every link and picture on the site exists; every jump lands.
  const outside = new Map<string, number>(), bad: string[] = [];
  for (const p of pages) {
    for (const [tag, el, attrs] of p.html.matchAll(/<(\w+)\b([^>]*)>/g) as Iterable<[string, string, string]>) {
      if (/\s(?:on\w+|style)="/i.test(attrs)) bad.push(`${p.l}: an inline handler or style the policy blocks: ${tag}`);
      for (const name of ["href", "src", "srcset", "poster"]) {
        const url = attr(attrs, name);
        if (url === undefined) continue;
        const rel = el === "link" ? attr(attrs, "rel") : undefined;
        if (rel === "canonical" || rel === "alternate") { if (!url.startsWith(SITE)) bad.push(`${p.l}: ${rel} ${url}`); continue; }
        if (el === "a" && external.test(url)) {
          if (!url.startsWith("https://")) bad.push(`${p.l}: a link that is not https: ${url}`);
          const host = new URL(url).host; outside.set(host, (outside.get(host) ?? 0) + 1); continue;
        }
        if (external.test(url)) { bad.push(`${p.l}: a request to another address: <${el} ${name}="${url}">`); continue; }
        const cut = url.indexOf("#"), hash = cut < 0 ? "" : decodeURIComponent(url.slice(cut + 1));
        const path = posix.normalize(posix.join(p.dir, decodeURIComponent(cut < 0 ? url : url.slice(0, cut)))).replace(/^\.$/, "");
        if (path.startsWith("..")) { bad.push(`${p.l}: leaves the site: ${url}`); continue; }
        const target = path === "" || path.endsWith("/") ? join(path, "index.html") : path;
        if (!existsSync(join(OUT, target))) { bad.push(`${p.l}: missing on the site: ${url}`); continue; }
        if (hash) {
          const to = langs.find((o) => join(dirOf(o), "index.html") === target) ?? (cut === 0 ? p.l : undefined);
          if (!to || !ids.get(to)!.has(hash)) bad.push(`${p.l}: a jump to a heading no page holds: ${url}`);
        }
      }
    }
  }
  for (const [, url] of css.matchAll(/url\("?([^")]+)"?\)/g)) {
    if (external.test(url!)) bad.push(`site.css: a request to another address: ${url}`);
    else if (!existsSync(join(OUT, url!))) bad.push(`site.css: missing on the site: ${url}`);
  }
  for (const b of bad) console.log(`      ${b}`);
  result(bad.length === 0, "requests stay on the site, every local link and picture exists, every jump lands");
  console.log(`      links readers click that leave the site: ${[...outside].map(([h, n]) => `${h} ${n}`).join(", ")}`);

  // 2. The content policy, and the script's hash.
  const policy = pages.every((p) => {
    const meta = p.html.match(/<meta http-equiv="Content-Security-Policy" content="([^"]*)">/)?.[1];
    const scripts = [...p.html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/g)];
    const hashes = [...(meta ?? "").matchAll(/'sha256-([^']+)'/g)].map((m) => m[1]);
    return meta?.startsWith("default-src 'none';") && /base-uri 'none'/.test(meta) && /form-action 'none'/.test(meta)
      && scripts.length === 1 && scripts[0]![1] === "" && hashes.length === 1 && hashes[0] === sha256(scripts[0]![2]!)
      && p.html.indexOf("Content-Security-Policy") < p.html.indexOf("<script");
  });
  result(policy, "every page has the content policy before its one script, and the script's hash matches");

  // 3. Each page's text is its README's.
  for (const p of pages) {
    const main = p.html.match(/<main id="text"[^>]*>([\s\S]*)<\/main>/)?.[1] ?? "";
    const want = visible(markdown(p.l)), got = visible(main);
    result(want === got, `/${dirOf(p.l)}: the text is ${src(p.l)}'s (${got.length} characters)`);
  }

  // 4. The language table, through the page's own script.
  const script = pages[0]!.html.match(/<script>([\s\S]*?)<\/script>/)![1]!;
  result(pages.every((p) => p.html.includes(`<script>${script}</script>`)), "every page carries the same script");
  result(pages.every((p) => (p.l === "en") === p.html.includes("<html lang=\"en\" data-pick>")), "only / picks a page");
  const table: [string, { languages: string[]; kept?: string; pick?: boolean; blocked?: boolean }, string | null][] = [
    ["de-AT, en", { languages: ["de-AT", "en"] }, "de/"],
    ["en-GB, tr", { languages: ["en-GB", "tr"] }, null],
    ["pt-BR", { languages: ["pt-BR"] }, "pt/"],
    ["ja, fr", { languages: ["ja", "fr"] }, "fr/"],
    ["ja", { languages: ["ja"] }, null],
    ["TR-tr", { languages: ["TR-tr"] }, "tr/"],
    ["zh-Hant-TW, es-419", { languages: ["zh-Hant-TW", "es-419"] }, "es/"],
    ["none", { languages: [] }, null],
    ["tr, English clicked", { languages: ["tr"], kept: "en" }, null],
    ["en, Deutsch clicked", { languages: ["en"], kept: "de" }, "de/"],
    ["ja, Português clicked", { languages: ["ja"], kept: "pt" }, "pt/"],
    ["fr, a kept value the site lacks", { languages: ["fr"], kept: "xx" }, "fr/"],
    ["de, storage blocked", { languages: ["de"], blocked: true }, "de/"],
    ["tr, on /tr/ itself", { languages: ["de"], pick: false }, null],
  ];
  for (const [name, o, want] of table) {
    const got = runScript(script, o).went;
    result(got === want, `${name}: ${want ? `opens /${want}` : "stays"}${got === want ? "" : `, got ${got}`}`);
  }
  const clicked = runScript(script, { languages: ["en"], pick: false }).click("tr");
  result(clicked === "tr" && runScript(script, { languages: ["en"], kept: clicked }).went === "tr/", "a click on Türkçe is kept, and / then opens /tr/");
  let blockedClick = true;
  try { runScript(script, { languages: ["en"], blocked: true }).click("tr"); } catch { blockedClick = false; }
  result(blockedClick, "a click with storage blocked throws nothing");

  // 5. A first visit's weight over the wire, the worst page in the worst setting.
  const wire = (path: string) => { const b = readFileSync(join(OUT, path)); return path.endsWith(".woff2") ? b.length : Bun.gzipSync(b).length; };
  let worst = { bytes: 0, where: "" };
  for (const p of pages) {
    for (const env of envs) {
      const got = new Set([join(dirOf(p.l), "index.html"), "site.css", "assets/logo-tile.svg", ...fonts.map((f) => `${FONTS}/${f.file}`)]);
      const local = (u: string) => posix.normalize(posix.join(p.dir, u));
      for (const block of p.html.match(/<picture\b[^>]*>[\s\S]*?<\/picture>|<img\b[^>]*>/g) ?? []) {
        const source = [...block.matchAll(/<source\b[^>]*>/g)].map((m) => m[0]).find((s) => matches(attr(s, "media") ?? "all", env));
        got.add(local(source ? attr(source, "srcset")! : attr(block.match(/<img\b[^>]*>/)![0], "src")!));
      }
      const bytes = [...got].reduce((n, f) => n + (existsSync(join(OUT, f)) ? wire(f) : 0), 0); // a missing file failed above
      if (bytes > worst.bytes) worst = { bytes, where: `/${dirOf(p.l)}, ${env.name}` };
    }
  }
  result(worst.bytes <= BAR, `a first visit is at most ${worst.bytes.toLocaleString("en")} bytes (${worst.where}), against ${BAR.toLocaleString("en")}`);
  return fails ? 1 : 0;
}

if (process.argv[2] === "--check") process.exit(check());
else await build();
