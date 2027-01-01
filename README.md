# unchrome

Can you take an Electron app and give it back without Chrome inside?

I tried it on [Gitify](https://github.com/gitify-app/gitify), a small app that shows your GitHub notifications. By hand, yes. With a tool that does it for any app, no.

**This experiment is finished. I stopped on 1 January 2027.**

![Gitify's notifications screen rebuilt in Rust](docs/gitify-in-rust.png)

This is not Gitify. It is the same screen rebuilt in Rust with [GPUI](https://www.gpui.rs), the toolkit behind the Zed editor.

## The numbers

| | Gitify | Rebuilt in Rust |
|---|---|---|
| Memory | 111 MB | 36 MB |
| Size on disk | 317 MB | 16 MB |
| Time to open | about 0.65 s | 0.24 s |

It is not a fully fair fight. Gitify was measured on its login page because nobody was signed in. The Rust one shows 9 made-up notifications and has no sign-in, no network and no tray icon, so a finished version would use more. All of it was measured on one Windows 11 PC. [Every run is here](migrations/gitify/reports).

## What worked

- **The screens.** Notifications, filters and settings all work with sample data. Open, mark as read, mark as done, unsubscribe, search, shortcuts, light and dark.
- **Staying light.** With 500 notifications it used 35 MB, about the same as with 9.
- **Converting screens.** The [converter](packages/convert) reads a React screen and the app's own stylesheet and writes Rust. It did Gitify's notification row and the 23 components inside it, and that Rust runs without hand edits.

![Three notification rows written by the converter](docs/written-by-the-converter.png)

## What did not

- **Keeping React.** [GPUIX](https://github.com/remorses/gpuix) draws React components natively, so it was the first thing I tried. An empty window took 216 MB, about twice the whole of Gitify.
- **Converting the whole app.** In Gitify, 47 of the 90 screen files call React hooks for more than translated text, so about half the screens have app logic mixed in. The converter leaves that logic out. One notification row needs more than 80 values that somebody has to fill in by hand, so the harder half of the work is still there.

## What I would try next

Leave the app's code alone. Run it in a very small JavaScript engine with a pretend web page, and only draw that page with Rust. I have not tested this. The engine would have to fit in about 19 MB to stay under half of Gitify's memory.

## Run it

```
cd migrations/gitify/app
cargo run --release
```

Add `-- many` for 500 notifications, or `-- empty`, `-- offline` or `-- failing` to see those states. Tested on Windows 11 with Rust nightly 2026-10-04.

## Read more

- [How it was measured, with the rules written before each test](migrations/gitify/reports)
- [Every change made while rebuilding it by hand](migrations/gitify/changes.md)
- [What the converter could not convert](migrations/gitify/converted/report.md)

This is an independent port. It is not made or endorsed by the Gitify team. Gitify is MIT licensed and its notice is kept next to the copied parts.
