# Gitify in Rust | every change made

This list was the starting point for the converter. It covers the notifications, filters and settings screens in `app/`, rebuilt by hand from Gitify v8.4.0 with GPUI 0.3.0. The converter in `packages/convert` now does part of the first table by itself.

## Could be converted by rule

| Gitify, in React | Here, in Rust | Note |
|---|---|---|
| Component function with props | Method on `MainView`, or a plain function when it needs no state | |
| Tailwind classes such as `flex items-center gap-2 px-3` | Methods with the same names: `.flex().items_center().gap_2().px_3()` | Most names match one to one |
| Tailwind values such as `pl-2.75` or `text-xxs` | `px(11.)`, `px(10.)` | Taken from the Tailwind scale |
| CSS variables for colours | Fields on one `Theme` struct | Values read from the released app's stylesheet |
| `condition && <Part />` | `.when(condition, ...)` or `.children(option)` | |
| `list.map(item => <Row />)` | `.children(items.map(...))` | |
| `group` and `group-hover:` | `.group(name)` and `.group_hover(name, ...)` | GPUI needs a unique name for each group |
| `onClick` and `event.stopPropagation()` | `.on_click(...)` and `cx.stop_propagation()` | |
| Octicon components | The same SVG files, built into the app | |
| `title` and `Tooltip` | `.tooltip(hint(...))` | GPUI has no default tooltip look, so one was written |
| TypeScript string unions | Enums | |
| `openExternalLink` | `cx.open_url` | |
| Clipboard | `cx.write_to_clipboard` | |

## Needed a decision

| Gitify, in React | Here, in Rust | Why |
|---|---|---|
| Zustand stores, TanStack Query and hooks | Plain fields on `MainView`, changed by methods | GPUI redraws a view when told to, so there is nothing to subscribe to |
| `useEffect` with a timer | A task that waits and then updates the view | Replacing the task cancels the old timer |
| `document.addEventListener('keydown')` | One key handler on the outermost element | It only hears keys while something inside has focus, so focus goes back to the outer element after every action |
| LegendList with sticky items | GPUI's `list`, plus a second copy of the header drawn on top | GPUI's list has no sticky items |
| `ExitCollapse`, a CSS grid animation | An animation on opacity and maximum height | |
| Rows of unknown height | An estimate of 48 px for rows that have not been drawn yet | GPUI's list drops its estimates the first time it is laid out, which made the scrollbar wrong on long lists. They are set again after that |
| Scrollbars that follow the content | After drawing, the page is drawn once more if its length changed | GPUI only knows how long a page is once it has been drawn |
| Pills that do not fit, measured with refs and `ResizeObserver` | `container_query`, with each pill's width worked out from its text | The width has to be known before drawing |
| Primer components: button, checkbox, switch, segmented control, label, popover | Written by hand in `views/` | GPUI has no ready-made controls |
| `<input>` | A text box of about 570 lines | GPUI has no text box. This one is adapted from its example |
| Browser scrollbar and arrow, Page and Home keys | Written by hand | GPUI does not have them |
| Browser Tab order | `.tab_index(0)` on every control, plus Tab and Shift+Tab bindings | |
| Inline code in titles | One text run with a background colour behind the code | Separate elements could not be cut off with an ellipsis |
| `date-fns` and the `relative-time` element | One small file | |
| `localStorage` | A JSON file, written to a draft first and then swapped in | A crash while saving cannot damage it |

## Different from Gitify

- **Emoji** come from Windows. Gitify draws Twemoji pictures.
- **Text** is drawn by Windows and not by Chrome, so letters look slightly different.
- **Escape** minimises the window. Gitify hides to the tray, and GPUI has no tray icon.
- **Theme** has System, Light and Dark. Gitify also has high contrast, colour-blind and dimmed themes, and a Glass design.
- **Hidden pills** are listed with their meaning when you point at the "more" pill. Gitify shows the pills themselves.
- **English only.**

## Not built

Signing in, real accounts and real requests, the tray icon, system notifications and sounds, start with Windows, updates, zoom, and the accounts page. Bitbucket, GitLab and Gitea. The data is a built-in sample.
