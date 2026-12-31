# Notifications screen | rules

Written on 31 December 2026, before the finished screen was measured. The two earlier tests used empty windows. This one asks whether the real screen, with working features, is still light.

## What is measured

The app in `app/`: Gitify's notifications, filters and settings screens in GPUI 0.3.0 and plain Rust. Release build, 500 x 400 window, its own settings file for every run. Avatars are small pictures built into the app. Nothing is downloaded.

| State | What is on the screen |
|---|---|
| Sample | 9 notifications from 2 accounts, the default |
| Many | 500 notifications in 25 repositories |
| Used | 500 notifications after 60 seconds of use: scroll to the end and back, open filters and settings, mark 10 as done |

## How it is measured

Same as before: private working set and committed memory, added up over every process the app starts, 30 seconds after the last window appears, 5 rounds. "Used" is read 30 seconds after the last action. Start-up is launch to visible window.

## Pass mark

Gitify's login page measured 111 MB private working set and 189 MB committed.

- **Pass:** all three states are at or under half on both, 55 MB and 95 MB.
- **Unclear:** some states or only one of the two numbers pass.
- **Fail:** the sample state is over half on both.

The comparison favours Gitify, because its login page is lighter than its notifications list would be. Measuring that list needs an account, and no account is used here.

There is no Tauri version of the screen. Its empty window already used 82 MB, over the limit before anything was added.
