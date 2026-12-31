# Other toolkits | rules

Written on 31 December 2026, before any of these windows were built or measured. GPUIX failed the [first test](01-empty-window-result.md), so the same question goes to three others.

## What is compared

| Name | Version | How it draws |
|---|---|---|
| GPUI | 0.3.0 | Plain Rust, DirectX |
| Slint | 1.19.1 | Rust, once with its default OpenGL renderer and once with its software renderer |
| Tauri | 2.13.1 | Rust with Edge WebView2, which is Chromium |
| GPUIX | 0.11.0 | Same build as the first test, included to check that this way of measuring gives the same answer |

Each one opens a 500 x 400 window from a release build. GPUI, Slint and Tauri have two screens:

- **Empty:** one dark box, as before. This decides pass or fail.
- **List:** 12 rows with two lines of text each, no data loading and no images. It shows what text costs. It does not decide anything.

## How it is measured

Same as the first test: private working set and committed memory, added up over every process the app starts, read 30 seconds after the last window appears. WebView2 processes count towards Tauri.

- 5 rounds. In each round the apps are opened one after another, left open together, then read. Each has its own memory, so they do not share a total.
- The starting order changes every round.
- Start-up is launch to visible window.
- Each window is moved so that its centre is not behind another test window.

## Pass mark

Gitify's medians from the first test were 111 MB private working set and 189 MB committed.

- **Pass:** the empty window is at or under half on both, 55 MB and 95 MB.
- **Unclear:** under half on only one of them.
- **Fail:** over half on both.

A pass means the toolkit is not ruled out. Only a finished screen with real data can prove the idea.
