# The converter

Part of a finished experiment. Work on it stopped on 1 January 2027, and the [main page](../../README.md) says why.

Reads React screens and the app's own built stylesheet, and writes Rust that draws the same screens with [GPUI](https://www.gpui.rs).

```
pnpm install
node packages/convert/src/cli.ts path/to/Screen.tsx --css path/to/built.css --out path/to/output
```

Needs Node 22.18 or newer, and `rustfmt`. Add `--icons octicons=path/to/svgs` to copy the icons the screen uses, and `--settings file.json` to set the themes and the window size.

## What comes out

- `src/screens` | one Rust file for each React component, plus the colours of each theme
- `assets/icons` | the icons those screens use
- `report.md` | everything that was not converted, with the file and line, and every value the app has to supply

## What it converts

Layout, colours, themes, hover and pressed styles, conditions, lists, icons, clicks, and the components inside each screen. Styles come from the built stylesheet, so Tailwind, CSS modules and plain CSS are all read the same way.

## What it does not convert

- App logic: saved data, network calls, effects and local state. These become fields that the app fills in.
- Text inputs, pop-ups, tables, video and anything drawn with SVG or canvas.
- Animations and keyboard focus styles.
- Component libraries other than Primer.

Words with their own font inside a line that can be cut short are drawn in the font around them, because GPUI measures the cut with one font.

It has been tried on one real app, Gitify, and a small made-up one in `tests/fixture`.
