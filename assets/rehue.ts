// Studio, re-coloured from the avatar. Every token keeps Studio's relative luminance Y exactly, so every
// contrast ratio is Studio's; only hue and chroma come from the picture (OKLCH).
type V3 = [number, number, number];
const lin = (c: number) => (c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
const gam = (c: number) => 255 * (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);
const rgb = (h: string): V3 => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)) as V3;
const hex = (v: number[]) => "#" + v.map(x => Math.round(Math.max(0, Math.min(255, x))).toString(16).padStart(2, "0")).join("");
const fromRgb = (r: number, g: number, b: number) => hex([r, g, b]);
const Y = (h: string) => { const [r, g, b] = rgb(h).map(lin); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const R = (a: string, b: string) => { const [x, y] = [Y(a), Y(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
const over = (fg: string, a: number, bg: string) => { const f = rgb(fg), b = rgb(bg); return hex(f.map((c, i) => c * a + b[i] * (1 - a))); };

function toOklch(h: string): V3 {
  const [r, g, b] = rgb(h).map(lin);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [L, Math.hypot(A, B), ((Math.atan2(B, A) * 180) / Math.PI + 360) % 360];
}
// null when out of sRGB gamut
function fromOklch(L: number, C: number, H: number): string | null {
  const A = C * Math.cos((H * Math.PI) / 180), B = C * Math.sin((H * Math.PI) / 180);
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3;
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3;
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3;
  const lr = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
  if (lr.some(v => v < -1e-4 || v > 1 + 1e-4)) return null;
  return hex(lr.map(v => gam(Math.max(0, Math.min(1, v)))));
}
// The colour at hue H and chroma C (lowered until in gamut) whose luminance equals target's.
function atY(target: string, C: number, H: number): string {
  const y = Y(target);
  for (let c = C; c >= 0; c -= 0.001) {
    let lo = 0, hi = 1, best: string | null = null;
    for (let i = 0; i < 40; i++) {
      const mid = (lo + hi) / 2, col = fromOklch(mid, c, H);
      if (!col) { // out of gamut: try the other side cannot be known, so test lightness direction by luminance of grey
        const g = fromOklch(mid, 0, H)!; if (Y(g) < y) lo = mid; else hi = mid; continue;
      }
      best = col; if (Y(col) < y) lo = mid; else hi = mid;
    }
    const col = fromOklch((lo + hi) / 2, c, H);
    // 4%: one 8-bit step near #2c is ~4% of Y, so a tighter bound strips the tint from dark steps.
    if (col && Math.abs(Y(col) - y) / Math.max(y, 1e-4) < 0.04) return col;
  }
  return target;
}

const P = { hair: "#842d3f", blush: "#ecb5cc", glow: "#c50944", ink: "#10000a" };
const NEUTRAL_H = 350, ACCENT_H = 8, DANGER_H = 40;
const hue = Object.fromEntries(Object.entries(P).map(([k, v]) => [k, toOklch(v)])) as Record<keyof typeof P, V3>;

// Studio v0.23.1 (theme.rs). Alpha tokens are stored solid, composited on the card.
const S = {
  dark: { chrome: [20, 20, 21], canvas: [14, 14, 15], canvas_dot: [46, 46, 50], dock: [17, 17, 18], card: [26, 26, 28], card_border: [40, 40, 44], field: [35, 35, 38], field_border: [52, 52, 57], hover: [44, 44, 48], pressed: [56, 56, 62], text: [236, 236, 240], text_dim: [150, 150, 158], text_faint: [96, 96, 104], icon: [196, 196, 204], accent: [139, 124, 246], accent_border_rgb: [160, 148, 255], accent_text: [214, 208, 255], separator: [38, 38, 42], primary_bg: [246, 246, 248], primary_text: [12, 12, 14], danger: [240, 96, 96], warning: [240, 190, 90] },
  light: { chrome: [246, 246, 248], canvas: [226, 226, 230], canvas_dot: [200, 200, 206], dock: [240, 240, 243], card: [252, 252, 253], card_border: [222, 222, 228], field: [242, 242, 245], field_border: [214, 214, 220], hover: [232, 232, 237], pressed: [220, 220, 226], text: [24, 24, 28], text_dim: [96, 96, 106], text_faint: [150, 150, 160], icon: [60, 60, 68], accent: [108, 92, 231], accent_border_rgb: [108, 92, 231], accent_text: [80, 64, 200], separator: [226, 226, 232], primary_bg: [20, 20, 24], primary_text: [250, 250, 252], danger: [210, 60, 60], warning: [190, 130, 20] },
} as const;
const ALPHA = { dark: { soft: 46 / 255, border: 110 / 255 }, light: { soft: 36 / 255, border: 120 / 255 } };
const NEUTRAL = ["chrome", "canvas", "canvas_dot", "dock", "card", "card_border", "field", "field_border", "hover", "pressed", "separator", "text", "text_dim", "text_faint", "icon", "primary_bg", "primary_text"];

const out: Record<string, Record<string, string>> = {}, studio: Record<string, Record<string, string>> = {};
for (const mode of ["dark", "light"] as const) {
  const s = Object.fromEntries(Object.entries(S[mode]).map(([k, v]) => [k, fromRgb(...(v as unknown as V3))]));
  const t: Record<string, string> = {};
  // Neutrals: the hair's hue at a whisper of chroma; dark surfaces a touch more so the tint reads at all.
  // Rose-wine (H 350, between the blush and the eyes' ink), not the hair's brown-red, which goes muddy on grey.
  for (const k of NEUTRAL) t[k] = atY(s[k], mode === "dark" ? (k.startsWith("text") || k === "icon" || k === "primary_bg" ? 0.008 : 0.006) : (k.startsWith("text") || k === "icon" || k === "primary_text" ? 0.012 : 0.005), NEUTRAL_H);
  // Crimson, a few degrees toward the blush from the glow line, so danger (H 40) stays apart.
  t.accent = atY(s.accent, 0.3, ACCENT_H);
  t.accent_text = atY(s.accent_text, mode === "dark" ? hue.blush[1] * 1.6 : hue.hair[1] * 1.2, mode === "dark" ? hue.blush[2] : hue.hair[2]);
  const borderSrc = mode === "dark" ? atY(s.accent_border_rgb, 0.3, ACCENT_H) : t.accent;
  for (const m of [s, t]) {
    const src = m === s ? s : t;
    src.accent_soft = over(src.accent, ALPHA[mode].soft, src.card);
    src.accent_border = over(m === s ? s.accent_border_rgb : borderSrc, ALPHA[mode].border, src.field);
  }
  // Danger moves to a coral red so it never reads as the crimson accent; Studio's luminance kept.
  t.danger = atY(s.danger, 0.2, DANGER_H);
  t.warning = s.warning;
  out[mode] = t; studio[mode] = s;
}

const checks: [string, string, string][] = [
  ["text / canvas", "text", "canvas"], ["text / card", "text", "card"], ["text / hover", "text", "hover"],
  ["text_dim / card", "text_dim", "card"], ["text_dim / field", "text_dim", "field"], ["text_faint / card", "text_faint", "card"],
  ["icon / chrome", "icon", "chrome"], ["field_border / field", "field_border", "field"], ["field_border / card", "field_border", "card"],
  ["card_border / dock", "card_border", "dock"], ["accent / card", "accent", "card"], ["white / accent", "#ffffff", "accent"],
  ["accent_text / accent_soft", "accent_text", "accent_soft"], ["primary_text / primary_bg", "primary_text", "primary_bg"],
  ["danger / card", "danger", "card"],
];
const v = (m: Record<string, string>, k: string) => k.startsWith("#") ? k : m[k];
for (const mode of ["dark", "light"] as const) {
  console.log(`\n== ${mode} ==\n${"token".padEnd(16)}${"studio".padEnd(10)}avatar`);
  for (const k of Object.keys(out[mode])) console.log(`${k.padEnd(16)}${studio[mode][k].padEnd(10)}${out[mode][k]}`);
  console.log(`\n${"pair".padEnd(28)}${"studio".padEnd(8)}avatar`);
  for (const [n, a, b] of checks) console.log(`${n.padEnd(28)}${R(v(studio[mode], a), v(studio[mode], b)).toFixed(2).padEnd(8)}${R(v(out[mode], a), v(out[mode], b)).toFixed(2)}`);
  const [La, Ca, Ha] = toOklch(out[mode].accent), [Ld, Cd, Hd] = toOklch(out[mode].danger);
  console.log(`accent vs danger hue gap ${Math.abs(Ha - Hd).toFixed(0)}°, ΔE_ok ${Math.hypot(La - Ld, Ca * Math.cos(Ha * Math.PI / 180) - Cd * Math.cos(Hd * Math.PI / 180), Ca * Math.sin(Ha * Math.PI / 180) - Cd * Math.sin(Hd * Math.PI / 180)).toFixed(3)}`);
}
console.log("\nhues", Object.fromEntries(Object.entries(hue).map(([k, [l, c, h]]) => [k, `L${l.toFixed(3)} C${c.toFixed(3)} H${h.toFixed(1)}`])));

const css = (sel: string, m: Record<string, string>) => `${sel} {\n${Object.entries(m).map(([k, x]) => `  --${k.replace(/_/g, "-")}: ${x};`).join("\n")}\n}`;
await Bun.write(import.meta.dir + "/rehue.css", [css('[data-src="avatar"] .dark', out.dark), css('[data-src="avatar"] .light', out.light), css('[data-src="studio"] .dark', studio.dark), css('[data-src="studio"] .light', studio.light)].join("\n"));
