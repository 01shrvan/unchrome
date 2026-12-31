# unchrome

Take an Electron app, get back the same app without Chrome inside.

Early experiment. Nothing here is ready to use yet.

The first target is [Gitify](https://github.com/gitify-app/gitify), rebuilt in Rust with [GPUI](https://www.gpui.rs), the toolkit behind the Zed editor. [GPUIX](https://github.com/remorses/gpuix), which draws React components natively, was tried first and [used too much memory](migrations/gitify/reports/01-empty-window-result.md).

The notifications, filters and settings screens work, with built-in sample data. There is no sign-in yet.

```
cd migrations/gitify/app
cargo run --release
```

Add `-- many` for 500 notifications, or `-- empty`, `-- offline` or `-- failing` to see those states. Tested on Windows 11 with Rust nightly 2026-10-04.

- [What was changed from the original](migrations/gitify/changes.md)
- [How it was measured, and the results](migrations/gitify/reports)

This is an independent port. It is not made or endorsed by the Gitify team.
