# Empty window test | rules

Written on 31 December 2026, before the comparison runs. One trial launch of the GPUIX window came first, only to prove it opens. It showed about 400 MB of committed memory after 4 seconds, so that one number was known when these rules were written.

## Question

Is an empty GPUIX window already too heavy for the finished app to use less than half of Gitify's memory?

## What is compared

| | GPUIX | Gitify |
|---|---|---|
| Build | `bun build --compile`, GPUIX 0.11.0 | Official v8.4.0 Windows release |
| Screen | One empty dark box | Login page, nobody signed in |
| Window | 500 x 400, open and visible | 500 x 400, open and visible |

Gitify is unpacked from its installer, not installed, and runs with its own data folder. Two of its settings are changed: the window stays open when it loses focus, and the global shortcut is off.

This is not a fair fight and is not meant to be. An empty window does less than a login page, so it can only rule GPUIX out. It cannot prove GPUIX is better.

## How it is measured

- Every process the app starts is counted, not only the first one.
- **Main number:** private working set, added up across those processes. This is the memory in RAM that belongs only to the app, and it is close to what Task Manager shows.
- **Second number:** committed private memory, added up the same way. Windows can push working set down when RAM is short, but not this one.
- Memory is read 30 seconds after the window appears.
- Start-up is the time from launching the app to its window being visible. It does not prove that the content has been drawn.
- Gitify starts hidden in the tray and shows its window when launched a second time. So it is launched again after half a second, and its start-up time is a rough figure.
- Size is every file the app needs on disk, after unpacking.
- 7 runs each, taking turns, so that anything else happening on the PC affects both.
- Median and range are reported. No run is dropped unless the window was not visible when memory was read, and any dropped run is listed.

Processor use and graphics memory are left for step 2.

## Stop rule

The finished screen has to use less than half of Gitify's memory.

- If the empty window's median is above half on the main number, stop.
- If only the second number is above half, it is not a pass. Report both and decide before building more.
- If both are under half, GPUIX is not ruled out. Nothing more than that.
