# unchrome

Take an Electron app, get back the same app without Chrome inside.

Early experiment. Nothing here is ready to use yet.

The first target is [Gitify](https://github.com/gitify-app/gitify), rebuilt in Rust with [GPUI](https://www.gpui.rs), the toolkit behind the Zed editor. [GPUIX](https://github.com/remorses/gpuix), which draws React components natively, was tried first and [used too much memory](migrations/gitify/reports/01-empty-window-result.md).

This is an independent port. It is not made or endorsed by the Gitify team.
