## Tailwind

- **Every Tailwind v4 stylesheet names its sources, and automatic detection is off.**

```css
@import "tailwindcss" source(none);
@source "../**/*.{ts,tsx}";
```

  Detection scans every file that git does not ignore, build output and binaries included, and
  turns bytes that look like classes into broken CSS. The error then names a line past the end of
  your file. It also never looks outside the app's folder, so classes used only in a shared package
  are missing without an error: that package gets its own `@source` line. Paths are relative to the
  stylesheet.
