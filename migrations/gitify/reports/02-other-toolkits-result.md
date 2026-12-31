# Other toolkits | result

31 December 2026. Rules: [02-other-toolkits-rules.md](02-other-toolkits-rules.md). Every run: [02-other-toolkits-runs.csv](02-other-toolkits-runs.csv).

**Two pass: GPUI in plain Rust, and Slint with its software renderer.** Tauri and Slint with OpenGL fail. GPUIX fails again with the same numbers as before.

## Empty window | decides

Median of 5 runs, range in brackets. Gitify's login page measured 111 MB and 189 MB in the first test.

| | Private working set | Committed | Result |
|---|---|---|---|
| Limit | 55 MB | 95 MB | |
| Slint, software renderer | 4 MB (4 to 4) | 5 MB | Pass |
| GPUI, plain Rust | 17 MB (17 to 20) | 33 MB | Pass |
| Slint, OpenGL renderer | 57 MB (57 to 60) | 141 MB | Fail |
| Tauri | 82 MB (79 to 83) | 133 MB | Fail |
| GPUIX | 218 MB (216 to 219) | 324 MB | Fail |

## List of 12 rows | does not decide

| | Private working set | Committed | Launch to visible window | App file |
|---|---|---|---|---|
| Slint, software renderer | 4 MB | 5 MB | 0.04 s | 12 MB |
| GPUI, plain Rust | 18 MB (18 to 26) | 40 MB | 0.14 s | 12 MB |
| Slint, OpenGL renderer | 60 MB | 145 MB | 0.35 s | 12 MB |
| Tauri | 85 MB | 142 MB | 0.04 s | 8 MB, plus WebView2 from Windows |

A visible window does not mean its content is drawn. This matters most for Tauri, whose page loads after the window appears.

## A correction to the first report

The first report estimated that plain Rust with GPUI would still be over the limit. That was wrong. GPUI opens the same window with about 17 MB, so most of GPUIX's memory comes from what GPUIX adds, not from GPUI.

Fixing GPUIX would still not be enough while it runs on Bun. Bun with the GPUIX library loaded is 54 MB before any window opens, which already uses up the 55 MB limit.

## Graphics memory

The rules leave this for step 2, but it could have hidden a cost, so it was read once with all six windows open. Shared and dedicated memory are added together, as Windows reports them.

| | Private working set | Graphics | Together |
|---|---|---|---|
| Slint list, software renderer | 4 MB | 0 MB | 4 MB |
| GPUI list | 18 MB | 18 MB | 36 MB |
| Slint list, OpenGL renderer | 60 MB | 27 MB | 87 MB |
| Tauri list | 85 MB | 20 MB | 105 MB |
| Gitify login page | 122 MB | 21 MB | 143 MB |
| GPUIX, empty | 218 MB | 12 MB | 230 MB |

The order stays the same, and GPUI stays under half of Gitify.

## Limits

- One PC, one day.
- These are test screens with no data, images, scrolling, tray icon or network calls. A finished app will use more.
- Windows from other apps covered many of the test windows while memory was read. GPUI's readings were similar either way.
- GPUI and Slint do not run React. Choosing either means rewriting Gitify's screens and logic, not reusing them.
