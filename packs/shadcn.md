## Components

- **If shadcn has it, use shadcn,** with its own variants, sizes and CSS variables, not ad-hoc
  classes.
- **Extend, never fork.** Close but not enough: add a `cva` variant to the component. When the
  layout itself has to change, change the primitive inside it. Never copy the file and let the two
  drift apart.
- **Take the primitive library shadcn emits.** Don't rewrite a generated component onto another one.
  Read which one it uses before writing selectors or composition: Radix has `asChild` and
  `data-[state=open]`, Base UI has `render` and `data-open`, and a wrong one fails silently.
- **A `className` does not always win.** The component's own variant classes can outrank it, and
  `cn()` does not merge across variants. Read its class list first.
- **One icon library per project:** the one named in § Working preferences, set as `iconLibrary` in
  every `components.json` so `shadcn add` writes the right import.
- **A component's dependency goes where the component lives.** In a monorepo, `shadcn add` can write
  it into the app instead of the shared package; move it.
