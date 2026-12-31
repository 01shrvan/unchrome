# Notifications screen | result

31 December 2026. Rules: [03-notifications-screen-rules.md](03-notifications-screen-rules.md). Every run: [03-notifications-screen-runs.csv](03-notifications-screen-runs.csv).

**Pass.** The working screen uses about a third of the memory of Gitify's login page, and all 15 readings are under both limits.

Median of 5 runs, range in brackets.

| | Private working set | Committed | Launch to visible window |
|---|---|---|---|
| Limit | 55 MB | 95 MB | |
| Sample, 9 notifications | 36 MB (29 to 43) | 62 MB (61 to 63) | 0.24 s |
| Many, 500 notifications | 35 MB (27 to 43) | 62 MB (61 to 64) | 0.18 s |
| Used, 500 after 60 seconds of use | 36 MB (30 to 46) | 65 MB (63 to 66) | 0.22 s |
| Gitify login page, first test | 111 MB | 189 MB | about 0.65 s |

- The number of notifications makes no clear difference, because only the rows on the screen are drawn.
- A minute of use added about 4 MB of committed memory. Longer use was not tested.
- The empty GPUI window was 17 MB, so the real screen costs about 19 MB more.
- The app file is 16 MB. Gitify takes 317 MB on disk.

## Graphics memory

Read once with two windows open, and it does not decide anything. Windows reports 27 MB of graphics memory for this app, so about 63 MB together. Gitify's login page was 143 MB together.

## Processor use when idle

Read once over 20 seconds: 2.5% of one core for this app, 2.1% for an empty GPUI window. So almost all of it comes from GPUI. Gitify was not measured for this.

## Limits of this result

- The data is a built-in sample. Real requests, downloaded avatars and a tray icon will add memory.
- Gitify was measured on its login page in the first test and was not measured again. Its notifications list needs an account.
- Two rounds ran at the same time, with six windows open. In four of the 15 readings another window was in front. Those readings were among the highest, so they do not help the result.
- After the five rounds, a missing scrollbar and one label were fixed. One more round on the fixed version read 32, 41 and 33 MB, inside the ranges above. It is round 6 in the list of runs and is not part of the medians.
- One PC: Windows 11, 1920 x 1080 at 125%.

## What was checked

45 tests press the real buttons and keys on the drawn screen: load, open, mark as read, mark as done, unsubscribe, refused actions, filters, search, every shortcut, copying links, saved settings, and the empty and offline states.

In the real window: marking 10 as done, scrolling, dragging the scrollbar, filters, search, both themes, Escape, closing, and settings after a restart. Opening a link in the browser was only checked in the tests.
