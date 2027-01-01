# unchrome

Take an Electron app, get back the same app without Chrome inside.

Early experiment. Nothing here is ready to use yet.

The [converter](packages/convert) reads React screens and writes them as native Rust screens. It can convert Gitify's notification row and the 23 components inside it. Most of an app's logic is still left to a person, and the converter lists those parts.

The first target is [Gitify](https://github.com/gitify-app/gitify), rebuilt in Rust with [GPUI](https://www.gpui.rs), the toolkit behind the Zed editor. [GPUIX](https://github.com/remorses/gpuix), which draws React components natively, was tried first and [used too much memory](migrations/gitify/reports/01-empty-window-result.md).

Before the converter, the whole main screen was rebuilt by hand to prove the idea. Its notifications, filters and settings screens work, with built-in sample data. There is no sign-in yet.

```
cd migrations/gitify/app
cargo run --release
```

Add `-- many` for 500 notifications, or `-- empty`, `-- offline` or `-- failing` to see those states. Tested on Windows 11 with Rust nightly 2026-10-04.

- [What the converter wrote for Gitify](migrations/gitify/converted), and [what it could not convert](migrations/gitify/converted/report.md)
- [What was changed from the original by hand](migrations/gitify/changes.md)
- [How it was measured, and the results](migrations/gitify/reports)

This is an independent port. It is not made or endorsed by the Gitify team.
