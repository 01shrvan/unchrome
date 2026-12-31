# Empty window test | result

31 December 2026. Rules: [01-empty-window-rules.md](01-empty-window-rules.md). Every run: [01-empty-window-runs.csv](01-empty-window-runs.csv).

**Stopped.** An empty GPUIX window uses about twice the memory of the whole Gitify app. It had to be under half.

| Median (range) | Empty GPUIX window | Gitify login page | Limit |
|---|---|---|---|
| Memory, private working set | 216 MB (216 to 217) | 111 MB (109 to 166) | 55 MB |
| Memory, committed | 324 MB (324 to 325) | 189 MB (187 to 264) | 95 MB |
| Start-up to visible window | 0.49 s (0.45 to 0.59) | 0.65 s (0.63 to 0.65), rough | none |
| Size on disk | 138 MB | 317 MB | none |
| Runs counted | 7 | 5 | |

Measured on Windows 11, Ryzen 5 8645HS, AMD Radeon 760M graphics, 16 GB RAM, 125% display scaling.

## Where the memory goes

Measured after the main test, to see what could be fixed. Median of 3 runs, private working set, read 30 seconds after launch.

| Program | Memory |
|---|---|
| Bun alone, no window | 44 MB |
| Bun with GPUIX loaded, no window | 54 MB |
| GPUIX with an empty 500 x 400 window | 215 MB |
| Same, with garbage collection when idle | 214 MB |
| Same, with a 100 x 80 window | 215 MB |

- Opening the window adds about 160 MB. Window size makes no difference.
- A bare DirectX device on the same graphics card adds about 12 MB, so the driver alone does not explain it.
- The memory is spread over many blocks of 2 to 16 MB. What they hold is not known yet.
- Bun and the loaded library account for about 54 MB. This report first estimated that plain Rust with GPUI would still be over the limit. The [second test](02-other-toolkits-result.md) measured it at 17 MB, so that estimate was wrong.

## Also found

- With GPUIX 0.11.0 and Bun 1.3.2, a plain `bun build --compile` leaves out GPUIX's native file and the app fails to start. `native/scripts/build.ts` works around it.
- The compiled app unpacks a 22 MB native file into the Temp folder. Seven copies were left behind during these tests, but none during the second test. The cause is not known. All runs were force-closed, so a normal exit was not checked.

## Runs left out

- Gitify run 2: its window was not visible when memory was read. The rules drop this.
- Gitify run 5: the script counted another app's processes by mistake, because Windows had reused a process number. The rules did not cover this. The script is fixed.

Keeping both runs moves Gitify's median from 110.7 MB to 111.4 MB, so the result is the same.

## Limits

- One PC, one day. Other graphics drivers may give different numbers.
- In 2 of the 7 GPUIX runs another window was covering it. Its memory did not change.
- Gitify was not signed in. A signed-in Gitify with notifications will use more, and so would a finished GPUIX screen.
