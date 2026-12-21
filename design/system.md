# gentle-desk design system

Synced 2026-12-17 from `apps/desktop/src/theme.css` (every color, shadow and row
token, all six theme blocks), `apps/desktop/src/app.css` (layout tokens,
typography, geometry, motion, component rules; it imports `./theme.css`) and
`apps/desktop/phone/src/phone.css` (the phone PWA's own tokens, geometry,
component rules). Values are recorded exactly as the sources declare them; nothing
invented.

Sources read, and never edited: `apps/desktop/src/theme.css`,
`apps/desktop/src/app.css`, `apps/desktop/phone/src/phone.css`.

Changes in this sync (2026-12-17): `theme.css` adds `--rose: #ff76c4` in all six
theme blocks (the brand rose's own pink, same value in every theme).
`app.css` adds the lateral agent thread drawer (`.thread-drawer`, `.td-head`,
`.td-title`, `.td-body`), the view modals (`.dlg.view-modal`, `.vm-head`,
`.vm-close`, `.vm-body`), the wider dialog (`.dlg.wide`, `min(760px, calc(100vw -
48px))`) and the dialog height/scroll bound (`max-height: calc(100vh - 32px)`,
`overflow-y: auto`, `overscroll-behavior: contain`); it removes the old Shell home
choices (`.home-setting`, `.home-choices`, `.home-choice`, `.home-restart`,
`.home-restart-go`) and the welcome choices (`.welcome-choices`,
`.welcome-choice`, `.welcome-pick`, `.welcome-badge`, `.welcome-where`);
the view modal gains an optional header action (`.vm-action`), an emphasized
title variant (`.vm-head.title-large .dt` at 20px/700, line-height 1.2) and a
content-fit variant (`.dlg.view-modal.fit` with `height: auto` bounded by
`max-height: calc(100vh - 48px)`), and the Usage pane becomes a stack of
`.ucards` cards (removing `--ucols`, `.usecs`, `.uprov` and `.ulimit`).
`phone.css` is resynced end to end for the redesigned PWA: the `--pwa-bottom`
floor is now `48px` (was `20px`), the header loses its bottom border and pads
`16px 16px 10px`, and the inbox, history/search, read-only preview, limit card,
loading skeleton, splash, notification sheet, tasks tab and new-chat sheet are
recorded. Gone are the old `.pwa-offer` card base, `.pwa-idle`, `.pwa-solo`,
`.pwa-warn` offer variants and the old inbox-card model.

Theme selection is one `data-theme` value on `<html>`; `system` is only the
default of a run that has not chosen one (`apps/desktop/src/theme.css`).

## Colors — theme `dark` (the default: `:root` and `[data-theme='dark']`)

Source: `apps/desktop/src/theme.css`.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--bg` | `#0e1116` | window and main-area base; text on a filled accent control | `apps/desktop/src/theme.css` |
| `--surface` | `#151a21` | sidebar, composer box, menus, popovers, dialog cards, tool card, phone cards and dock | `apps/desktop/src/theme.css` |
| `--surface2` | `#1c222b` | hover fill of rows/buttons/icons, settings cards, notice and error bodies, inline code and code blocks, tags/counts, phone cards and options | `apps/desktop/src/theme.css` |
| `--border` | `#2b333d` | 1px hairlines, inset hover rings, dashed separators, scrollbar thumb, gauge and bar tracks, phone hairlines and rings | `apps/desktop/src/theme.css` |
| `--text` | `#e4e8ee` | body copy and every primary label | `apps/desktop/src/theme.css` |
| `--muted` | `#9aa4b2` | secondary labels, hints, quiet status lines, icons at rest | `apps/desktop/src/theme.css` |
| `--faint` | `#7d8593` | tertiary text: placeholder, key hints, uppercase section labels, metadata lines, disabled tint | `apps/desktop/src/theme.css` |
| `--accent` | `#7aa2f7` | focus ring, selected text, links, filled primary action, focus borders, spinner top, context fill, model glyph, selected phone chip/tab | `apps/desktop/src/theme.css` |
| `--rose` | `#ff76c4` | brand rose's own pink (`hsl(326, 100%, 73.1%)`) for the rose mark; phone splash wordmark cells and shadow | `apps/desktop/src/theme.css` |
| `--tint` | `rgba(122, 162, 247, 0.14)` | selected row/tab/menu-item band, user bubble, gate card background, phone selected tab/chip and `.pwa-said` line | `apps/desktop/src/theme.css` |
| `--success` | `#7edc9a` | ok tag, success tag text, a tool card's done mark, live dot | `apps/desktop/src/theme.css` |
| `--warning` | `#e7b455` | warning notice edge, warning tag, reached limit, ≥75 % gauge tone, `tc-cut` border, question-zone and warning-band tone | `apps/desktop/src/theme.css` |
| `--danger` | `#ff8585` | error edge and title, destructive button, helper stop square, ≥95 % gauge tone, failed call's first line, recording mark | `apps/desktop/src/theme.css` |
| `--shadow` | `0 8px 24px rgba(0, 0, 0, 0.45)` | dialog cards, menus, status-panel tooltips | `apps/desktop/src/theme.css` |
| `--row-h` | `34px` | fixed height of one sidebar tree row | `apps/desktop/src/theme.css` |

## Colors — theme `light` (`[data-theme='light']`)

Source: `apps/desktop/src/theme.css`. Same roles as the dark block.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--bg` | `#f2f4f7` | window base | `apps/desktop/src/theme.css` |
| `--surface` | `#ffffff` | cards, menus, composer, sidebar, phone cards and dock | `apps/desktop/src/theme.css` |
| `--surface2` | `#e9edf2` | hover fills, settings cards, notice bodies, inline code | `apps/desktop/src/theme.css` |
| `--border` | `#cfd5dd` | hairlines, rings, separators | `apps/desktop/src/theme.css` |
| `--text` | `#17202a` | primary text | `apps/desktop/src/theme.css` |
| `--muted` | `#576272` | secondary text | `apps/desktop/src/theme.css` |
| `--faint` | `#6b7686` | tertiary text | `apps/desktop/src/theme.css` |
| `--accent` | `#2e5bd7` | focus, selection, primary action | `apps/desktop/src/theme.css` |
| `--rose` | `#ff76c4` | brand rose's own pink (`hsl(326, 100%, 73.1%)`) for the rose mark; phone splash wordmark cells and shadow | `apps/desktop/src/theme.css` |
| `--tint` | `rgba(46, 91, 215, 0.1)` | selected band, user bubble, gate card | `apps/desktop/src/theme.css` |
| `--success` | `#166e38` | ok tag | `apps/desktop/src/theme.css` |
| `--warning` | `#8a5800` | warning edge and tag | `apps/desktop/src/theme.css` |
| `--danger` | `#c22f37` | danger edge, destructive action | `apps/desktop/src/theme.css` |
| `--shadow` | `0 8px 24px rgba(23, 32, 42, 0.18)` | cards, menus, popovers | `apps/desktop/src/theme.css` |
| `--row-h` | `34px` | one sidebar row | `apps/desktop/src/theme.css` |

## Colors — theme `Gentle`

Source: `apps/desktop/src/theme.css`.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--bg` | `#06080f` | window base | `apps/desktop/src/theme.css` |
| `--surface` | `#06080f` | sidebar and cards, flush with the base | `apps/desktop/src/theme.css` |
| `--surface2` | `#0d0f14` | hover fills and card bodies | `apps/desktop/src/theme.css` |
| `--border` | `#313342` | hairlines and rings | `apps/desktop/src/theme.css` |
| `--text` | `#f3f6f9` | primary text | `apps/desktop/src/theme.css` |
| `--muted` | `#8394a3` | secondary text | `apps/desktop/src/theme.css` |
| `--faint` | `#96a2b0` | tertiary text | `apps/desktop/src/theme.css` |
| `--accent` | `#7fb4ca` | focus, selection, primary action | `apps/desktop/src/theme.css` |
| `--rose` | `#ff76c4` | brand rose's own pink (`hsl(326, 100%, 73.1%)`) for the rose mark; phone splash wordmark cells and shadow | `apps/desktop/src/theme.css` |
| `--tint` | `#161d2e` | selected band, user bubble, gate card | `apps/desktop/src/theme.css` |
| `--success` | `#b7cc85` | ok tag | `apps/desktop/src/theme.css` |
| `--warning` | `#deba87` | warning edge and tag | `apps/desktop/src/theme.css` |
| `--danger` | `#cb7c94` | danger edge, destructive action | `apps/desktop/src/theme.css` |
| `--shadow` | `0 8px 24px rgba(0, 0, 0, 0.6)` | cards, menus, popovers | `apps/desktop/src/theme.css` |
| `--row-h` | `34px` | one sidebar row | `apps/desktop/src/theme.css` |

## Colors — theme `Gentleman-Cute`

Source: `apps/desktop/src/theme.css`.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--bg` | `#060407` | window base | `apps/desktop/src/theme.css` |
| `--surface` | `#100a0f` | sidebar and cards | `apps/desktop/src/theme.css` |
| `--surface2` | `#100a0f` | hover fills and card bodies (same value as `--surface`) | `apps/desktop/src/theme.css` |
| `--border` | `#563040` | hairlines and rings | `apps/desktop/src/theme.css` |
| `--text` | `#f6eff3` | primary text | `apps/desktop/src/theme.css` |
| `--muted` | `#a78e9b` | secondary text | `apps/desktop/src/theme.css` |
| `--faint` | `#d7a0b8` | tertiary text | `apps/desktop/src/theme.css` |
| `--accent` | `#f095c8` | focus, selection, primary action | `apps/desktop/src/theme.css` |
| `--rose` | `#ff76c4` | brand rose's own pink (`hsl(326, 100%, 73.1%)`) for the rose mark; phone splash wordmark cells and shadow | `apps/desktop/src/theme.css` |
| `--tint` | `#2a1523` | selected band, user bubble, gate card | `apps/desktop/src/theme.css` |
| `--success` | `#b4e7c7` | ok tag | `apps/desktop/src/theme.css` |
| `--warning` | `#f2b86d` | warning edge and tag | `apps/desktop/src/theme.css` |
| `--danger` | `#ff718f` | danger edge, destructive action | `apps/desktop/src/theme.css` |
| `--shadow` | `0 8px 24px rgba(0, 0, 0, 0.6)` | cards, menus, popovers | `apps/desktop/src/theme.css` |
| `--row-h` | `34px` | one sidebar row | `apps/desktop/src/theme.css` |

## Colors — theme `Gentleman-Sexy`

Source: `apps/desktop/src/theme.css`. Shares every value with `Gentleman-Cute`
except `--accent`, `--tint` and `--success`; `--shadow` is identical.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--bg` | `#060407` | window base | `apps/desktop/src/theme.css` |
| `--surface` | `#100a0f` | sidebar and cards | `apps/desktop/src/theme.css` |
| `--surface2` | `#100a0f` | hover fills and card bodies (same value as `--surface`) | `apps/desktop/src/theme.css` |
| `--border` | `#563040` | hairlines and rings | `apps/desktop/src/theme.css` |
| `--text` | `#f6eff3` | primary text | `apps/desktop/src/theme.css` |
| `--muted` | `#a78e9b` | secondary text | `apps/desktop/src/theme.css` |
| `--faint` | `#d7a0b8` | tertiary text | `apps/desktop/src/theme.css` |
| `--accent` | `#f43888` | focus, selection, primary action | `apps/desktop/src/theme.css` |
| `--rose` | `#ff76c4` | brand rose's own pink (`hsl(326, 100%, 73.1%)`) for the rose mark; phone splash wordmark cells and shadow | `apps/desktop/src/theme.css` |
| `--tint` | `#2e0f1f` | selected band, user bubble, gate card | `apps/desktop/src/theme.css` |
| `--success` | `#d2cbd0` | ok tag (a neutral, not a green) | `apps/desktop/src/theme.css` |
| `--warning` | `#f2b86d` | warning edge and tag | `apps/desktop/src/theme.css` |
| `--danger` | `#ff718f` | danger edge, destructive action | `apps/desktop/src/theme.css` |
| `--shadow` | `0 8px 24px rgba(0, 0, 0, 0.6)` | cards, menus, popovers | `apps/desktop/src/theme.css` |
| `--row-h` | `34px` | one sidebar row | `apps/desktop/src/theme.css` |

## Colors — theme `system` (`[data-theme='system']`)

Source: `apps/desktop/src/theme.css`. Dark values above; under
`@media (prefers-color-scheme: light)` these apply instead.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--bg` | `#f2f4f7` | window base when the reader prefers light | `apps/desktop/src/theme.css` |
| `--surface` | `#ffffff` | cards, menus, composer, sidebar | `apps/desktop/src/theme.css` |
| `--surface2` | `#e9edf2` | hover fills, settings cards, notice bodies, inline code | `apps/desktop/src/theme.css` |
| `--border` | `#cfd5dd` | hairlines, rings, separators | `apps/desktop/src/theme.css` |
| `--text` | `#17202a` | primary text | `apps/desktop/src/theme.css` |
| `--muted` | `#576272` | secondary text | `apps/desktop/src/theme.css` |
| `--faint` | `#6b7686` | tertiary text | `apps/desktop/src/theme.css` |
| `--accent` | `#2e5bd7` | focus, selection, primary action | `apps/desktop/src/theme.css` |
| `--rose` | `#ff76c4` | brand rose's own pink (`hsl(326, 100%, 73.1%)`) for the rose mark; phone splash wordmark cells and shadow | `apps/desktop/src/theme.css` |
| `--tint` | `rgba(46, 91, 215, 0.1)` | selected band, user bubble, gate card | `apps/desktop/src/theme.css` |
| `--success` | `#166e38` | ok tag | `apps/desktop/src/theme.css` |
| `--warning` | `#8a5800` | warning edge and tag | `apps/desktop/src/theme.css` |
| `--danger` | `#c22f37` | danger edge, destructive action | `apps/desktop/src/theme.css` |
| `--shadow` | `0 8px 24px rgba(23, 32, 42, 0.18)` | cards, menus, popovers | `apps/desktop/src/theme.css` |
| `--row-h` | `34px` | one sidebar row | `apps/desktop/src/theme.css` |

`theme.css` also sets `color-scheme`: `dark` for `dark`, `Gentle`,
`Gentleman-Cute`, `Gentleman-Sexy`; `light` for `light`; `light dark` for
`system`.

## Layout tokens

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--fresh-max` | `720px` | max width of the new-session view's column (the hero and its box), between the old 560 and the thread's 880 | `apps/desktop/src/app.css` (`:root`) |
| `--chat-max` | `880px` | max width of `.thread-in` and `.composer-dock`, so the box lines up with the thread; ~75 characters at the base font | `apps/desktop/src/app.css` (`:root`) |
| `--chrome-row-h` | `52px` (`48px` under `@media (max-width: 900px)`) | the ONE height of the chat header, the status panel's tablist and the thread drawer header, so their bottom borders share a line | `apps/desktop/src/app.css` (`:root`, `@media (max-width: 900px)`) |
| `--settings-chrome` | `180px` | what the Settings card's own title and Close row take out of the window, so `.settings-body` can be bounded at `calc(100vh - var(--settings-chrome))` | `apps/desktop/src/app.css` (`.dlg.settings`) |
| `--row-h` | `34px` | one sidebar tree row | `apps/desktop/src/theme.css` |
| `--rail-w` | `44px` | the right-edge navigation rail's column (`.app` grid ends with `var(--rail-w)`) | `apps/desktop/src/app.css` |

## Component-scoped properties

Custom properties the app's code sets on an element; none has a fixed value in
CSS.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--dot` | `var(--dot)` | one 6px palette dot of a theme card, `.tc-dot`; not declared in CSS | `apps/desktop/src/app.css` (`.tc-dot`) |
| `--d` | `var(--d)` / `calc(var(--d) * 0.55)` | stagger of the wordmark typing animation (`.wm-cell`/`.wm-shadow`) and phone splash wordmark; not declared in CSS | `apps/desktop/src/app.css` (`:root` consumers), `apps/desktop/phone/src/phone.css` (splash) |
| `--mono` | `var(--mono, ui-monospace, SFMono-Regular, 'Cascadia Mono', Consolas, monospace)` | the monospace stack of `.mode-fail code`; never declared | `apps/desktop/src/app.css` (`.mode-fail code`) |

## Phone PWA tokens (`apps/desktop/phone/src/phone.css`)

The phone PWA draws with the desktop's own tokens: `phone.css` is loaded after
`theme.css`'s tokens are active, and the six `data-theme` blocks above colour the
phone exactly as they colour the window (all 15 theme tokens apply unchanged).
`phone.css` declares only two custom properties of its own — the safe-area floors:

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--pwa-top` | `4px`; `max(env(safe-area-inset-top, 0px), 4px)` under `@supports (padding: env(safe-area-inset-bottom))` | top padding of `.pwa-app`; also added to `.pwa-full`'s top padding | `apps/desktop/phone/src/phone.css` |
| `--pwa-bottom` | `48px`; `max(env(safe-area-inset-bottom, 0px), 48px)` under `@supports (padding: env(safe-area-inset-bottom))` | bottom padding of `.pwa-app`; also added to `.pwa-sheet` and `.pwa-full` padding and `.pwa-toast` offset | `apps/desktop/phone/src/phone.css` |

The floors are deliberate: an installed Android PWA can report
`env(safe-area-inset-bottom)` as `0` while drawing under a three-button navigation
bar (48px), so the floor keeps the composer above the bar; a larger reported inset
wins.

## Typography

- Desktop base: `font: 14px/1.5 -apple-system, 'Segoe UI', Roboto, 'Helvetica
  Neue', Arial, sans-serif` on `body` (`apps/desktop/src/app.css`). UI text
  inherits it; `button, input, select, textarea` re-declare `font: inherit` and
  `color: inherit`.
- Phone base: `font: 15px/1.5` the same system stack on `body` (`apps/desktop/phone/src/phone.css`).
- Monospace: `ui-monospace, 'Cascadia Code', Consolas, monospace` (`app.css`; the
  theme cards' miniature uses `ui-monospace, 'SF Mono', Consolas, monospace` and
  the welcome card's paths `ui-monospace, 'Cascadia Mono', Consolas, monospace`;
  `.mode-fail code` reads `var(--mono, ui-monospace, SFMono-Regular, 'Cascadia
  Mono', Consolas, monospace)`). Used at 10px (theme miniature), 10.5–13px
  elsewhere: code, paths, model names, versions, tool-card command and output
  (12.5 / 12.2), the context rail's percentage (10.5), the About/General facts
  (12.5 / 12 / 13), the settings rail note comes from the same house mono on
  `.tver`/`.tname`; the phone's `.pwa-step` uses the same stack at 12.5px.
- Desktop scale in use (`apps/desktop/src/app.css`): 10px (theme miniature,
  status-panel tab count), 10.5px (context rail label, mode-pop caption,
  mode-fail code), 11px (tags, table headers, uppercase labels, attachment chips,
  session-mode button, `.ubadge`), 11.5px (mode note, tool-card footer and "+N
  more", home chat age, `.copy-word`), 12px (hints, secondary lines, footers,
  pills, key hints, theme-card name, usage share and reset line — the most used
  size), 12.2px (tool-card output), 12.5px (quiet pane lines, subtabs, provider
  names, usage window label and row, dialog path and consequence lines, tool-card
  command, thinking row, About/General facts and fix hints), 13px (base UI text,
  menus, rows, notices, buttons, activity line, reasoning text, `.tool-card`
  body, thread drawer title), 13.5px (`.voice-card h4`), 14px (body, header title
  under 900px, helper thread name, usage provider name), 15px (small dialog titles), 16px (markdown h2, welcome h2, whats-new title),
  18px (markdown h1), `clamp(18px, 2.2vh + 10px, 24px)` (the home title), 20px
  (new-session title, the view modals' emphasized title — Usage and Engram — and
  the Profile name and Settings dialog title and pane heading), 26px (welcome card h1).
- Phone scale in use (`apps/desktop/phone/src/phone.css`): 10px
  (`.pwa-thumb-lbl`), 11px (`.pwa-n`, `.pwa-steps` counters,
  `.pwa-asked-title`), 11.5px (`.pwa-ask-k`, `.pwa-doc-sz`, `.pwa-todo-group`),
  12px (header context, online chip, card headers/counts, folders, ages, hints,
  labels, menu subtitle, task meta/counts, quick label, foot, tiny notes),
  12.5px (band, drop/sub lines, agent meta and `.pwa-step`, `.pwa-offer-err`,
  `.pwa-said`, `.pwa-todo-note`), 13px (bubble, empty state, `.pwa-note-warn`,
  tiles, workspace chips, history count, refusal icon, toast, asked text),
  13.5px (`.pwa-ask-m`, floating pill, `.pwa-offer-p`, `.pwa-steps` items,
  `.pwa-plain p`), 14px (view switch, inbox subtitle `.pwa-s`, search fields,
  workspace rows, sheet paragraph, limit body/action), 14.5px (refusal
  paragraph), 15px (phone base, inbox title, workspace button, doc name,
  `.pwa-offer-t`, `.pwa-plain h2`, todo title, ghost action), 16px (small header
  title, question, primary action, task number), 17px (menu, sheet, fullscreen
  and limit titles), 18px (header title); 500/600/700/800 are used for emphasis
  (500 metadata/counts, 600 labels/actions, 700 header/primary/priority/task
  number, 800 badges and the refusal mark).
- Weights: 600 for titles, section labels, filled actions and selected tabs;
  desktop uses 700 on the selected status-panel count, `.settings-pane .uname`,
  `.vm-head.title-large .dt` and `.pvename`; phone adds 500/700/800 as listed; nothing else is
  heavier than body.
- Section labels are 11–12px uppercase with `letter-spacing: 0.05em`–`0.08em` in
  `--faint`, or 12px/600 in `--muted` with `letter-spacing: 0.02em` for sidebar
  group headers, pane headings and the tool card's tool name; `.agents th` uses
  11px/600 uppercase `0.05em` in `--faint`.
- Line heights outside the base: 1.2 (row sub-line, phone bubble), 1.3
  (markdown headings), 1.35–1.4 (menu items, mode-opt description, phone inbox
  titles/subtitles/folders, fullscreen title, usage window, tool-card
  miniature), 1.4 (hints, `.pwa-hint`, `.pwa-ta`, `.pwa-toast`-style lines, menu
  items), 1.45–1.5 (dialog consequence lines, About/General fix hints, phone
  threads and sheets), 1.55 (a dialog's consequence line, `.twhy`, phone
  assistant and sheet paragraphs), 1.1 (`.fnt-step-aa`), 1 (preview chip,
  context chip, whats-new version pill, tool-card kind chip, status count);
  phone also declares 16px/20px/22px line boxes for its meta, empty, limit and
  task rows.
- Phone base copy uses the same system stack; monospace appears only in
  `.pwa-step` (12.5px). Touch-target text sits inside 44px-minimum controls.

## Spacing

- Desktop rhythm declared across `apps/desktop/src/app.css`: 1 / 2 / 3 / 4 / 5 /
  6 / 7 / 8 / 9 / 10 / 12 / 14 / 16 / 18 / 20 / 22 / 24 / 26 / 28 / 30 / 32 /
  36px.
- Gaps: 8px is the house default (buttons row, row icon slot, composer, dialog
  actions, tool-card header, notice/tags); 6px is the composer row's own rhythm;
  10px for notice/fatal rows and the header title line; 4px 10px for wrapping
  metadata rows; 18px between thread messages and between the settings rail and
  pane; 14px between settings rail columns/cards.
- Card padding: dialogs 18px (settings card 20px 24px, view-modal head
  `10px 14px 10px 18px`), settings profile card 12px 14px, tool card 8–10px,
  whats-new header 20px 24px 14px and notes 16px 24px, welcome card 32px 36px,
  voice card 12px 14px.
- Inset text offsets: dock lines (`.why`, `.keys`, `.drop`, `.refused`) take
  `padding-left: 16px` so they align with the composer's text; notices pad
  `8px 8px 8px 12px`; the thinking row's text pads `0 20px 0 20px`; the
  context-rail label sits `padding-bottom: 4px` inside `margin: 0 10px 10px`.
- Settings geometry (`app.css`): card `min(860px, calc(100vw - 48px))`,
  `padding: 20px 24px`, `gap: 16px`, `--settings-chrome: 180px`; body flex at
  `gap: 20px`, `height: clamp(380px, 60vh, 560px)`,
  `max-height: calc(100vh - var(--settings-chrome))`; side rail 184px, 14px
  gaps, `padding: 2px 14px 0 0` with a 1px right border; search field 28px tall;
  rail entries 36px; theme grid 3 columns at 12px gaps; pane
  `padding: 4px 12px 24px 4px`, `scrollbar-gutter: stable` with a 24px bottom
  fade mask.
- Status panel column (`.app.panelopen`): third grid column `var(--status-w, 320px)`
  (resizable 280–560px, default 320); with the sidebar collapsed/floating the grid is
  `minmax(0, 1fr) var(--status-w, 320px)`.
- Phone geometry (`apps/desktop/phone/src/phone.css`): every touch target is at
  least 44px tall (back/bell/new/more/clip 44×44, view-switch options 44px, send/
  stop 44×44, chips/search/workspace rows 44px, question options 48px, primary
  action 48px, field 44px, history row 56px); chat rows `.pwa-open` min-height
  64px; `.pwa-inbox` padding `0 16px 24px`, `.pwa-box` margin `0 0 24px`,
  `.pwa-chat` margin-top 8px; header `padding: 16px 16px 10px` with no bottom
  border; thread gap 14px and padding 16px; dock padding `8px 12px 6px`, entry
  padding 6px and radius 16px; sheet padding `12px 16px calc(24px +
  var(--pwa-bottom))`, top radius 20px; fullscreen padding `calc(12px +
  var(--pwa-top)) 14px calc(14px + var(--pwa-bottom))`; splash gap
  `clamp(18px, 4vh, 34px)`.

## Radius

`apps/desktop/src/app.css`: 1px (context-rail track and fill), 2px (recording
wave bars), 4px (inline code, user-bubble corner, tool-card chevron, mode-fail
code, `.twhy code`, chip `.x`), 5px (a message's copy button, the tool card's
kind chip and duration chip), 6px (skip link, `.tc-cut`, `.mh .rn`, attachment
chips, `.composer .chips .more`, `.home-quiet`, `.ic` tooltip, `.row .rn`), 7px
(a theme miniature, session-mode options and buttons), 8px (buttons, rows,
inputs, icon buttons, rail tabs, subtabs, segmented controls, font picker
rows/lists, filter/options, voice-card buttons, `.update-go`/`.update-quiet`,
`.home-chat`, dialog fields), 10px (notices, menus, tool card, `.md pre`, `.new`,
`.pill`, `.thumb`, welcome found, `.welcome-go`, `.install-failed`, gate,
session-mode popover, font preview, theme cards, `.home-go`), 12px (popovers,
settings profile card, font list, voice card), 14px (dialog cards, user bubble,
`.ucard`), 16px (welcome card), 18px (composer), 999px (composer `.ic`, thumb
`.take`, tags, scrollbar thumb, whats-new version pill, voice progress, composer
spinner, status count, install bar, usage `.ubar` and `.ubadge`), 50% (activity
dots, spinners, theme card dots, mic, recording dot, whats-new note dots),
`8px 8px 0 0` (folder tabs), `14px 14px 4px 14px` (desktop user message).
`apps/desktop/phone/src/phone.css`: 3px (stop square), 6px (skeleton bars, thumb
label), 9px (view-switch option), 10px (back, bell, new and more buttons), 12px
(view switch, question options, field, asked prompt, search, doc/thumb cards,
quick strip, workspace rows, todo items), 14px (fullscreen editor, agent cards,
read-only block, primary action, saved block), 16px (inbox chat card, entry box,
tiles, new-chat workspace button, history row, picker, saved rows), 20px (limit
card, stop sheet top corners `20px 20px 0 0`), 999px (pills, chips, badges, toast,
grip, search, limit action, task bar), 50% (send/stop, live dot, rings, dots,
icon circles, steps counter, toggle thumb), `16px 16px 4px 16px` (phone user
bubble and skeleton bubble), `16px 0 0 16px` (active chat open corner).

## Shadows and elevation

- `--shadow` (`0 8px 24px …` per theme) on `.dlg` (including the settings,
  whats-new, wide and view-modal cards), `.menu`, and the status-panel
  `.sp-tab-tip`.
- Fixed shadows, not the token: `.popover` `0 8px 24px rgba(0, 0, 0, 0.4)`,
  `.fnt-list` `0 8px 24px rgba(0, 0, 0, 0.4)`, `.mode-pop` `0 8px 24px rgba(0, 0,
  0, 0.35)`, the floating sidebar `8px 0 24px rgba(0, 0, 0, 0.45)`.
- Phone fixed shadows: `.pwa-pill` `0 6px 18px rgba(0, 0, 0, 0.45)`, `.pwa-ask`
  `0 -10px 24px rgba(0, 0, 0, 0.35)`, `.pwa-toast` and `.pwa-bubble`
  `0 6px 18px rgba(0, 0, 0, 0.5)`; `.pwa-splash-rose` carries
  `filter: drop-shadow(0 10px 28px color-mix(in srgb, var(--accent) 28%,
  transparent))`; `.pwa-hsearch:focus-within` and `.pwa-search:focus-visible`
  draw `box-shadow: 0 0 0 1px var(--accent)`.
- Scrims: `.ovl` `rgba(0, 0, 0, 0.5)` at z-40 with the dialog card at z-41; the
  narrow-window sidebar's `.scrim` `rgba(0, 0, 0, 0.45)` at z-30 with the sidebar
  at z-40; phone `.pwa-scrim` `rgba(0, 0, 0, 0.5)`.
- Inset ring `inset 0 0 0 1px var(--border)` is the house hover outline for rows,
  rail tabs, menu items and icon buttons; the danger/warning/info notice edge is
  `inset 3px 0 0` in its tone, the model error box is a 1px danger border plus a
  3px inset danger edge, the voice warning card is a 1px
  `rgba(231, 180, 85, 0.55)` border plus a 3px inset `--warning` edge.
- Z order: phone bubble 4, status-panel tooltip 5, menus 15, icon tooltips 20,
  popovers / session-mode popover / font list / skip link / sidebar scrim 30,
  dialog scrim and floating sidebar 40, dialog card 41, phone splash 1000.
## Motion

- Transitions: 120ms ease on hover/selection for the settings rail entries,
  `.settings-pane .subtabs` tabs, `.settings-rail` and `.settings-pane .subtabs`
  background/color, theme cards, settings buttons, font-segment radios, the
  composer's session-mode chevron, `.think .chev` transform, `.settings-pane
  .alink` border-color, `.sp-tab-count` color/background, `.copy.copy-said`
  color, and `.row .ago` opacity; `.copy` opacity is 100ms ease. Phone adds
  `.pwa-wschev` transform 120ms ease-out, `.pwa-toggle-thumb` transform and
  background 120ms ease-out, and `.pwa-splash` opacity 250ms ease-out.
- Keyframes: `wm-type` / `wm-shadow` 460ms ease-out backwards (wordmark typing,
  delayed by `var(--d)`), `pane-in` 120ms ease both (settings pane swap), `pulse`
  1.2s ease-in-out infinite (the Working mark, 50% opacity 0.35), `tc-spin`
  0.9s linear infinite (a tool card's running spinner, the working row's 9px
  spin, the session mode's pending dots, a Working mark's arc path around the
  viewBox centre, and the phone's `.pwa-spin` at 900ms), `activity-pulse` 1.2s
  ease-in-out infinite with 0.2/0.4s delays (three dots, 0.25→1 opacity),
  `install-progress-travel` 1.6s ease-in-out infinite (npm wait bar, a 32 % bar
  travelling its 4px track), `breathe` 1.4s ease-in-out infinite (50% opacity
  0.45 on a recording mic/rec dot), `spin` 900ms linear infinite (composer
  dictation spinner), `pwa-pulse` 1400ms ease-in-out infinite (50% opacity 0.5
  on phone skeleton bars, only under `prefers-reduced-motion: no-preference`),
  `pwa-splash-bloom` 760ms `cubic-bezier(0.22, 1, 0.36, 1)` backwards (rose
  splash: opacity 0 + scale .78 rotate -8deg to 55% opacity 1 scale 1.04 rotate
  1.5deg to 100% scale 1 rotate 0), and `pwa-splash-type` / `pwa-splash-shadow`
  270ms ease-out `calc(var(--d) * 0.55)` backwards (phone wordmark cells: opacity
  0 → 1, fill `#fff` → rose 35% white → `--rose`; shadow opacity 0 → 1).
- `@media (prefers-reduced-motion: reduce)` kills every transition and animation
  globally on desktop; the Working mark keeps its still glyph and its arc stops
  turning; the install bar becomes a still full-width bar at opacity 0.6;
  `.composer .mic.mic-on svg` and `.composer .rec .dot` stop breathing; the
  composer `.spin` stops; phone `.pwa-spin` stops; the phone skeleton never
  pulses because its animation is gated behind `no-preference`; and the phone
  splash, rose and wordmark cells lose animation and transition.
## Component rules

- **Shell** — `.app` is a grid of `var(--sidebar-w, 280px) minmax(0, 1fr)`
  (sidebar resizable 220–420px, default 280); `.app.scollapsed` and
  `.app.soverlay` become one column, and `.soverlay .side` floats at
  `min(var(--sidebar-w, 280px), 85vw)` over a `.scrim`; `.app.panelopen` adds the
  status panel's `var(--status-w, 320px)` third column (`minmax(0, 1fr)
  var(--status-w, 320px)` when the sidebar is collapsed/floating). The widths are
  stored in the app config (`panel_widths`) and painted as the `--sidebar-w`,
  `--status-w` and `--thread-w` custom properties on `.app`. Each visible panel
  edge has a focusable `role="separator"` handle (`.resizer`, 8px hit area, 2px
  accent line on hover/focus/drag): drag previews live and commits on release,
  ArrowLeft/ArrowRight step 16px (sidebar widens moving right; status and thread
  widen moving left), Home/End jump to the panel's min/max and double-click
  resets its default. The agent thread drawer uses `flex: 0 0 var(--thread-w,
  360px)` (resizable 260–560px, default 360) with the existing 55% max-width
  guard. `html, body`, `#app`, `.app` and `.main` use
  `overflow: clip` (the window never scrolls; the thread does). `#app` is a flex
  column so `.fatal` and `.app` split the window. `.side` is `--surface` with a
  1px right border and `padding: 12px 10px 8px`; `.side-toggle` is a 30px square,
  radius 8px, hover `--surface2`. `.foot` is bottom-anchored (`margin-top: auto`),
  6px gaps, top border, and its icon buttons suppress the hover ring; its gear
  `.dot` is 6px of `--accent` at `top/right: 5px`, decoration only. `.preview-chip`
  is plain 12px `--muted` footer text, `margin-left: auto`, hover `--text`. The
  `.update` row: `--surface2`, bottom border, 13px, `padding: 8px 16px`; its bar
  is 160×6 and its two buttons are radius 8px `padding: 3px 10px` at 12px
  (`.update-go` filled accent, `.update-quiet` transparent with `--border`).
- **Chat header** (`.mh`): `height: var(--chrome-row-h)` (52px, 48px under
  900px), `padding: 0 20px`, bottom border, h1 15px/600 with ellipsis; at ≤900px
  it tightens to `0 12px` and the title drops to 14px; `.sp` is its flexible
  spacer (`flex: 1`, `min-width: 8px`). Inline rename (`.mh .rn`) is 26px high,
  `--bg` fill, 1px accent, radius 6px, `padding: 0 6px`.
- **Chat pane** (`.chat-pane`): one tree with two faces. With rows it is the
  thread over the composer; `.chat-pane.is-fresh` centres the hero and the
  composer above the middle (`justify-content: safe center`, `padding: 24px 24px
  clamp(24px, 8vh, 96px)`) and hides the empty thread, and its `.composer-dock`
  and `.chat-pane-status` narrow to `min(var(--fresh-max), 100%)` (720px).
  `.chat-pane-status` sits in `.chat-pane-dock` above the composer, outside the
  scrolling thread, at `width: min(var(--chat-max), calc(100% - 48px))` and
  `margin: 0 auto 6px`, so the status row stays fixed at any scroll position and
  a new chat draws it too. `.chat-pane-body >
  .thread-lane` takes what the composer leaves (`flex: 1 1 0; min-height: 0`).
  `.new-session` is the hero: rose (a canvas, 18px under), title 20px/600
  (`margin: 0 0 12px`), `.new-session-where` 12px `--muted` (`margin: 0 0 8px`).
- **Warm start** (`.home`): the centred column under the header — rose with 30px
  under it, `.home-title` `clamp(18px, 2.2vh + 10px, 24px)`, `.home-where` with
  the workspace in 600 and the dim part in `--muted`, `.home-go` (accent-filled,
  radius 10px, `padding: 9px 16px`, 600, hover `brightness(1.08)`; `:disabled`
  turns to `--surface2` with `--faint` text and `--border` border), `.home-why`
  is a 2px-gap grid at `margin: 10px 0 0`, `.home-reason` in `--warning` 12px,
  `.home-recents` at `min(400px, 100%)` with an 11px uppercase `.home-kicker`
  (`letter-spacing: 0.08em`) whose 10px inset matches the rows, `.home-chat` rows
  (13px, radius 8px, `padding: 7px 10px`, hover `--surface2`) with a 11.5px
  `.home-chat-age`, and `.home-others`/`.home-quiet` as quiet links. A window
  shorter than 600px starts at the top and scrolls (`.home` padding
  `18px 20px 22px`, `.home-rose` margin-bottom 20px, `.chat-pane.is-fresh`
  padding `16px 16px 24px`, `.new-session-rose`/`.new-session-title` margin-bottom
  8px); under 640px the sides drop to 16px and the one action stretches.
- **Thread** — `.thread` `padding: 28px 24px 12px`, scrolls; `.thread-in` is a
  column at `max-width: var(--chat-max)` with 18px gaps. A user message `.msg.u`
  is `--tint`, `border-radius: 14px 14px 4px 14px`, `padding: 8px 14px`,
  `max-width: 78%`, right-aligned; an assistant message `.msg.a` is
  `padding: 0 4px` of plain text. `.copy` is a 24px text-action that only exists
  under the pointer or when focused (14px stroke glyph, radius 5px, `--faint`,
  hover `--surface2` + `--text`); `.copy.copy-said` grows to hold its
  `.copy-word` (11.5px, `line-height: 1`), `.copy-copied` is `--success`,
  `.copy-failed` is `--danger`.
- **Markdown** (`.md`): blocks `margin: 0 0 12px`; headings 18/16/14px with
  `margin: 16px 0 8px` and line-height 1.3; lists `padding-left: 22px`; inline
  `code` is `--surface2`, radius 4px, `padding: 1px 5px`, 13px; `pre` is
  `--surface2` with a 1px `--border`, radius 10px, `padding: 10px 12px`,
  `overflow: auto`, `overflow-wrap: normal`; `blockquote` takes a 2px `--border`
  left edge, `padding-left: 12px`, `--muted`; links are `--accent`; `.md` breaks
  long tokens with `overflow-wrap: anywhere`, and `.md table` is
  `border-collapse: collapse; display: block; width: max-content; max-width:
  100%; overflow-x: auto` so a table scrolls inside its own frame instead of
  widening the thread; cells are 1px `--border` with `padding: 4px 8px`,
  left-aligned, `overflow-wrap: anywhere`.
- **Tool card** (`.tool-card`, `design/tool-card/`): ONE quiet card — `--surface`
  fill, 1px `--border`, radius 10px, `overflow: hidden`. Header `.tc-head` at
  `padding: 8px 10px`, `min-height: 34px`, with a 14px stroke glyph in `--muted`,
  `.tc-tool` 12.5px/600 `letter-spacing: 0.02em`, a monospace `.tc-chip` 11px on
  `--surface2` (border, radius 5px, `padding: 3px 6px`), and `.tc-cut` (11.5px,
  `--warning` border, radius 6px, `padding: 1px 6px`) marking a payload that did
  not arrive whole. `.tc-chev` is a quiet 14px chevron (radius 4px, hover
  `--surface2`). The command `.tc-cmd` is monospace 12.5px `--text` on
  `--surface2` between two hairlines, `padding: 8px 10px`, prefixed `$ ` for a
  shell; `.tc-out` is 12.2px `--muted` `padding: 8px 10px` with one `.tc-line`
  block per line and the first line of a failure in `.tc-line-error`
  (`--danger`); `.tc-more` is a full-width 11.5px `--faint` row (`padding: 5px
  10px`, border-top) counting the folded lines; `.tc-foot` is 11.5px with
  tabular numbers, `padding: 6px 10px`, a 13px mark (`--success`, `.bad`
  `--danger`) and a `.tc-spin` while it runs.
- **Reasoning row** (`.think-row`): NOT a card — `.think-row` is a 6px-gap
  column; the inline 12.5px `--muted` trigger has an accent 13px spark, a
  duration chip (`--surface2`, 1px border, radius 5px, tabular, `padding: 0
  5px`), a 12px chevron that rotates 90° with a 120ms transform transition, and
  the text behind a 2px `--border` left edge at `margin: 0 0 0 20px`,
  `padding-left: 10px`, 13px `--muted`, pre-wrap.
- **Working row** (`.work`): lives in `.chat-pane-status` in the composer dock,
  fixed above the composer and outside the scrolling thread, in normal and new
  chats alike. `.work` is a 6px-gap column; `.work-line` is one
  faint line (`padding: 0 4px`, 11.5px, gap 6px) with a 9px spinner and the
  elapsed seconds in tabular numbers (`.t` muted), and at its right the
  session-mode icon button (24px round, transparent, no visible label; icon-only
  with `data-tip` name; `.tone-accent` `--accent`, `.tone-warning` `--warning`,
  `.tone-danger` `--danger`, quiet `--muted`; `.wait` turns it `--faint`; its
  `.dots` is a 9px `--muted` spinner). The mode menu rows carry a 26px tinted
  icon tile (`.mi`, tone-coloured), the name and its description, and the check
  in the third column. `.mode-pop` is a fixed
  292px card at radius 10px, `padding: 5px`, with a 10.5px faint `.cap` and
  `.mode-opt` rows on a `14px 1fr` grid (`padding: 6px 8px`, radius 7px); `.nm`
  12.5px/600, `.ds` 11px/1.35 muted in column 2, `.hot .nm` danger. `.mode-sep`
  is a 1px `--border` rule at `margin: 4px 6px`; `.mode-conf` is the same card
  (`padding: 8px 9px 9px`) asking one question with `.mode-btn` (12px, radius
  7px, `padding: 4px 11px`) and `.mode-btn.go` in danger; `.mode-fail` is one
  11px `--danger` line under the row (`padding: 0 4px`), its code at 10.5px on
  `--surface2`.
- **Status row chips** (`thread/StatusChips.svelte`, `.work-chips`): compact
  icon+count buttons in the Working row before the session-mode control, showing
  running/total for helpers (`users` icon) and background jobs (`activity` icon),
  each with `data-tip`/`aria-label` and a `--surface` popover above it. The
  helpers popover lists active/total counts, agent rows and an "Open Agents
  (Ctrl+Shift+A)" button; the jobs popover lists label, status and elapsed time.
  Only rendered when helpers or jobs slices exist.
- **Effort picker** (`composer/EffortPicker.svelte`, `.eff-*`): the model chip's
  level pill (`data-glyph="effort"`, `aria-haspopup="dialog"`) opens a popover
  with a 7-stop track (`off` through `max`), a hidden range input for keyboard,
  the current level caption and a "Pensamiento en el chat" Hide/Show toggle
  persisted in `localStorage` (`gentle-desk:thinking-visible`). Hidden thinking
  filters reasoning rows out of the thread.
- **Right rail** (`panel/PanelRail.svelte`, `.panel-rail`, 44px): right-edge
  vertical navigation. Arrow toggles the right panel; Files/Changes, Review and
  Tasks select the right panel's fixed view (StatePanel renders no tablist);
  Agents opens the Agents modal; Usage and Profile open their modals; Engram and
  Settings open their dialogs at the bottom. Settings carries the update dot and
  waiting name; Usage swaps its label back to "Back to chat" while open.
- **Agents modal** (`panel/AgentsDialog.svelte`, `.ag-*`): a wide
  (`min(1180px, calc(100vw - 48px))`) modal with Agentes/Trabajos tabs (no
  Activity), a left table with clocks/counts, a right detail pane (model, cost,
  time, turns, tools, usage tokens, reasoning effort, last step) and an "Open
  thread" action that dispatches `SelectHelper` and closes the modal. Jobs tab
  lists the chat's background jobs.
- **Sidebar footer version**: `.foot .version-chip` shows `v{app_version}`
  instead of the old Preview badge; Settings and Engram moved to the rail.
- **Model error** (`.err`): `--surface2` fill, 1px `--danger` border plus a 3px
  inset danger left edge, radius 10px, `padding: 10px 12px`; its title `.et` is
  600 in `--danger`, `.em` plain `--text` pre-wrap. The fatal launcher bar
  (`.fatal`) reuses that language across the window top (`padding: 10px 16px`,
  bottom border, 13px).
- **Placeholder / empty states**: `.placeholder` is `--muted` on
  `padding: 28px 24px`; `.empty` is `padding: 18px 10px` with a 13px/600 `.et`
  and a 12px `--muted` `.notice-line` indented 10px (`.empty .btn` margin-top
  10px).
- **Activity**: `.activity` is 13px `--muted` with three 4px dots (3px gaps,
  6px left margin) that pulse in sequence — reduced motion leaves three still
  dots.
- **Notices**: `.notices` floats over the chat in its own column box, anchored
  `calc(var(--chrome-row-h) + 10px)` under the header, right-aligned inside a
  20px inset, `z-index: 20`, with 8px gaps and `pointer-events: none` so the chat
  stays usable; it never takes a row, so notices do not push the thread or the
  composer. `.notice` takes pointer events, is `--surface2`, 1px `--border`,
  radius 12px, `padding: 10px 8px 10px 14px`, 13px/1.45, `width: min(560px, 100%)`,
  `box-shadow: var(--shadow)`, and enters with `notice-in` 160ms ease-out (none
  under reduced motion); `.err`/`.warn`/`.info` add the 3px inset edge in
  `--danger`/`--warning`/`--accent` before the shadow.
- **Profile apply result**: the child's own answer sits in a `.pvanswers` card
  (`--surface2`, 1px `--border`, radius 10px, `padding: 10px 14px`, 3px inset
  `--accent` edge, max-height 132px scrolling inside), a 22px `--tint` circle with
  the accent check at the left, one `.pvanswer` per note (verbatim, `pre-wrap`)
  separated by a `--border` rule. `.pvfail` uses the same card with the `--danger`
  edge and text.
- **Buttons** (`.btn`): 1px `--border`, `--surface2` fill, `--text`, radius 8px,
  `padding: 6px 14px`; hover `border-color: --accent`; `:disabled` opacity 0.55.
  Variants: `.primary` (accent border; in the whats-new modal and settings panes
  filled accent with `--bg` text and weight 600), `.d` (danger border+fill, `--bg`
  text), `.accent` in the settings dialog (filled accent, `--bg` text, 600, hover
  `brightness(1.08)`; `aria-disabled` opacity 0.55 with no hover border change),
  and `.dlg.settings .btn` keeps a 120ms ease border/background transition. Icon
  buttons (`.ic`): 32px square, transparent, `--muted`, radius 8px, hover
  `--surface2` + `--text` + inset 1px ring; `aria-disabled` = opacity 0.4 with
  no hover; `[data-tip]` draws a 12px `--text`-on-`--bg` tooltip (`padding: 6px
  8px`, radius 6px, `line-height: 1`, 6px below the button, z 20; `.tip-r`
  aligns it right); `.tip-side` hangs it into the sidebar (`right: calc(100% +
  6px)`, top 50%, `translateY(-50%)`) so the tree's scroll box cannot clip it.
  The composer's send/stop circle is 36px at radius 999; `.ic.fill` is
  accent-on-`--bg` and brightens with `filter: brightness(1.1)` on hover;
  `.ic.danger` colours the glyph `--danger`.
- **Chat header + lateral drawers**: the chat header (`.mh`) lives inside
  `.view.chat`, not above `.views`, so when a file preview or agent thread drawer
  opens its own `--chrome-row-h` header shares the same top line; the chat column
  keeps `minmax(0, 1fr)` and the drawer caps at 55% of `.views` (file preview and
  thread use the same resizer rule). The right panel's resizer sits at its left
  edge: `right: calc(var(--status-w) + var(--rail-w) - 4px)` to account for the
  44px rail column.
- **Composer dock**: `.composer-dock` is `width: min(var(--chat-max), calc(100% -
  48px))` centred with `margin: 0 auto 20px`. `.composer` is a column with 4px
  gap, 1px `--border`, radius 18px, `--surface`, `padding: 8px 12px 6px 16px`,
  and a 2px accent outline on `:focus-within`. The prompt box is `.msg-box`:
  `.msg-mirror` draws the same text with each `[img#N]` marker as an inline
  `.tok` chip (`--tint` fill, `--accent`, image glyph + `#N`), and the textarea
  on top keeps transparent glyphs, `display: block`, `caret-color: --text`, the `--faint`
  placeholder, `padding: 4px 0`, 24px minimum to 120px maximum, `line-height:
  1.5`; a drag over it (`.over`) turns the border accent and the fill `--tint`.
  Attached images (`.shots`) sit inside the composer above the text as 64px
  rounded tiles with a `#N` badge and the remove button. Queued prompts wait
  above the composer as `.queued` rows (truncated `.qt` text in `--muted` plus
  the quiet `.qedit` pencil + Edit action), up to two per chat.
  - The composer's ONE row under the input is `.row` and therefore collides with
    the sidebar row, so it resets height, padding, radius, background, shadow and
    cursor and keeps its own 12px layout. `.grp` groups keep a 6px rhythm with no
    group hover; `.vsep` is a 1px × 14px `--border` hairline; `.grow` is the
    flexible gap (`min-width: 6px`); `.folder` is the only 600 thing in the row
    (12px `--text`, ellipsized). The branch moved to the Cambios panel footer
    (changes-tree-viewer).
  - `.att` is the 26px clip button (radius 6px, `--faint`, hover `--surface2` +
    `--text`, disabled opacity 0.5, 15px stroke glyph). `.chips` holds the
    attached files: 11px chips, radius 6px, 1px `--border`, `padding: 2px 4px 2px
    6px`, `max-width: 260px`, name in `--text` and an `.x` that turns `--text`;
    a file outside the chat's folder is `.out` (a `color-mix` warning border and
    warning text, `.why` at opacity 0.85), `.more` is dashed and quiet, and one
    `.warn` / `.attach-failed` line says it in `--warning` / `--danger` (11px).
  - Under it: `.why` (12px `--muted`, margin 6px top), `.keys` (12px `--faint`,
    margin 8px top), `.drop` (12px accent, margin 0 0 8px), `.refused` (12px
    `--danger`, margin 6px top), each inset 16px.
- **Voice dictation** (`.composer .mic`, `.voice-card`): the microphone is a
  quiet 32px round button beside Send (transparent, `--muted`, hover `--surface2`
  + `--text`, `aria-disabled` opacity 0.45, 17px stroke 1.8 glyph); `.chosen`
  takes `--tint` + `--accent`, `.mic-on` takes
  `background: rgba(255, 133, 133, 0.16)`, `--danger`, and its glyph breathes
  (`breathe 1.4s`). `.rec` is the recording strip (`padding: 6px 2px`, 9px
  danger dot, tabular time, 24px wave of 3px bars at opacity 0.75). `.voice-card`
  sits above the box (`--surface`, 1px border, radius 12px, `padding: 12px 14px`,
  `margin-bottom: 10px`), h4 13.5px, p 12.5px/1.5 `--muted`, `.btn` 5px 12px at
  12.5px with `.pri` filled accent, `.prog` 6px radius 999 track with accent
  fill, `.meta` 12px `--faint` tabular; `.warn` uses the warning border/inset edge
  and warning title. Its spinner (`.composer .spin`) is 14px, 2px accent border
  with transparent top, `spin 900ms linear infinite`. `.composer .note` is 12px
  `--faint`.
- **Context chip** (`.ctx-wrap` / `.ctx-chip` / `.ctx-pop`): a chart-pie icon (not
  the Usage rail's gauge) and the percentage in the composer row (12px `--muted`, tabular, radius 10px, hover
  `--surface2`; `.warning` `--warning`, `.danger` `--danger`). Its click opens the
  details popover (`position: absolute` above the chip, 232px, `--surface`, 1px
  border, radius 12px, `--shadow`, `padding: 10px 12px`) with a `.cap` title, a
  `.rows` definition list (used tokens, context window, usage) and a 5px rounded
  `.bar` fill in the chip's tone.
- **Model chip**: `.chip` is an inline-flex 4px-gap wrapper; `.pill-select` is
  relative; `.pill` is border-less, radius 10px, `padding: 3px 6px`, 12px
  `--faint`, hover `--surface2`; the value is 600 when the pill is not `.faint`,
  and `.pill .g-model` tints the select's glyph `--accent`. `.chip .state` is
  12px `--faint` nowrap. `.popover` opens upward (`bottom: calc(100% + 4px)`),
  `width: max-content`, `--surface`, 1px border, radius 12px,
  `box-shadow: 0 8px 24px rgba(0,0,0,0.4)`, `padding: 4px`, `max-width: 320px`,
  `max-height: 300px`, `z-index: 30`; its `.filter` is 200px wide, margin 2px,
  radius 8px with an accent border on focus; `.option` is 12px, radius 8px,
  `padding: 6px 8px`, with `.active` on `--surface2` and
  `[aria-selected='true']` in `--accent`; a `.hint` inside is 11px `--faint`.
- **Attachments**: `.shot` is relatively positioned inside `.shots` (8px gaps);
  `.thumb` is 64×64 with `object-fit: cover`, radius 10px, 1px `--border`,
  `--surface` fill; `.n` is the `#N` badge at the bottom-left; `.take` removes
  one at 18px radius 999 over `color-mix(in srgb, var(--bg) 78%, transparent)`,
  turning `--danger` on hover.

- **Cambios explorer** (`.changes`, changes-tree-viewer T2): the panel tab is a
  workspace file explorer. `.ch-head` names the folder with its icon and a quiet
  refresh `.ic` (26px); `.ch-search` is a `--surface2` field with 1px border,
  radius 8px and accent focus border; `.ch-list` is a virtualized 26px-row tree
  (`role="tree"`, rows `.ch-row` with hover `--surface2`, selected `--tint`,
  chevron rotating 120ms, folders-first order, `.ch-dot` at the right in
  `--warning`/`--success`/`--danger` by mark, search hits with an accent `mark`
  highlight). `.ch-foot` pins the current branch (mono 11px) with the `±N` added
  plus deleted totals; `.ch-note`/`.ch-state` are 11.5px `--faint` (error
  `--danger`) notes for truncated/pending/empty/failure states.
- **File preview drawer** (`.file-drawer`, changes-tree-viewer T3): the lateral
  drawer shares the agent thread's column (`var(--thread-w)`, max 60%, `--surface`,
  left border) with a 52px `.fd-head` (file icon, 13px/600 name, close `.ic`).
  `.fd-body` shows the mono `--faint` relative path, then `.fd-scroll` with
  `.fd-code` (12px mono, 1.55 line-height): a sticky `.fd-gutter` of line numbers
  in `--faint` with a right border and the `.fd-text` pre content. Loading,
  failure, binary and truncated notes reuse `.fd-state`/`.fd-note`.

- **Sidebar**: wordmark cells fill `--accent` and animate in with
  `wm-type 460ms ease-out var(--d) backwards`, each over a shadow cell of
  `color-mix(in srgb, var(--accent) 24%, transparent)`. `.new` is the 38px
  full-width New session button: 1px `--border`, radius 10px, `--surface2`, weight
  600, hover accent border, `aria-disabled` opacity 0.55 with the border held.
  `.wh` pane header `margin: 14px 0 6px`, `padding-left: 10px`, h2 12px/600
  `--muted` `letter-spacing: 0.02em`; `.gh` group heading `padding: 14px 10px 4px`
  in the same style. `.preview-chip` is the plain footer label noted under Shell.
- **Sidebar rows** (`.row`): height `var(--row-h)` (34px), radius 8px,
  `padding: 0 10px`, 13px `--text`; hover `--surface2` + inset 1px ring;
  selected `background: --tint`; folder rows weight 600, chat rows
  `padding-left: 42px` and a real 44px right slot for the actions icon
  (`.frow .row.chat { padding-right: 44px }`, workspace header
  `padding-right: 76px`); `.sub` is 12px `--muted` at line-height 1.2 and `.ago`
  12px `--muted`, which fades to opacity 0 (120ms) while the row's actions show.
  Actions icons are absolutely placed (`right: 6px` for the new-chat, `right: 38px`
  for the workspace menu), revealed on row hover, focus-within or `menu-open`
  (and `data-visible='true'`), with transparent hover and no ring. Inline rename
  (`.row .rn`) is 22px high, `--bg`, 1px accent, radius 6px.
- **Working / stop marks**: `.mark` is a 16px stroke glyph (`stroke-width: 2`,
  round caps, `currentColor`); `.mark.m-working` adds
  `animation: pulse 1.2s ease-in-out infinite` and its `path` turns with
  `tc-spin 0.9s linear infinite` around the viewBox centre, one state class
  only, so the five still marks never move. Reduced motion stops both.
- **Menus** (`.menu`): `--surface`, 1px `--border`, radius 10px, `--shadow`,
  `padding: 6px 0`, `min-width: 210px`, `overflow: hidden`, `z-index: 15`
  (`.chat-menu` 190px; chat and workspace menus capped at
  `calc(var(--sidebar-w, 280px) - 24px)`); items are full-width, left-aligned, radius 0,
  `padding: 7px 12px`, 13px, line-height 1.4, nowrap; hover and
  `[data-highlighted]` fill `--tint`; a danger item (`.d`) takes `--danger` text
  only.
- **Dialogs** (`.dlg`): fixed centre, `width: min(440px, calc(100vw - 32px))`,
  `max-height: calc(100vh - 32px)`, `overflow-y: auto`, `overscroll-behavior:
  contain` (settings `min(860px, calc(100vw - 48px))`, whats-new `min(560px,
  calc(100vw - 32px))`, wide `min(760px, calc(100vw - 48px))`), `--surface`,
  1px `--border`, radius 14px, `padding: 18px`, `--shadow`, over the `.ovl`
  scrim (`rgba(0,0,0,0.5)`, z-40 / z-41).
  Title `.dt` 15px/600 `margin: 0 0 6px`; labels 12px/600 `--muted`
  `margin: 14px 0 6px`; fields (`.dlg input`, `.dlg .field`) are full width with
  a 1px `--accent` border, radius 8px, `padding: 7px 10px`, `--bg` fill, 13px;
  `.dlg .area` is vertically resizable and inherits the font; `.dlg .msg` is
  13px `--muted`; `.dlg .opts` stacks 6px gaps at `margin-top: 10px`; `.acts` is
  right-aligned flex with 8px gaps and `margin-top: 16px` (the settings card
  zeroes that margin, since its own 16px gap separates the row). A dialog's
  consequence line `.why` is 13px at line-height 1.55 with only its scope in
  `--text`/600; `.why.err` (and its bold scope) turns `--danger`. `.path` is
  monospace 12.5px `--muted`; a `details` disclosure is a plain list of 12.5px
  `--muted` rows (`padding: 5px 2px 5px 14px`) with 1px dashed separators and an
  accent 12.5px summary line that underlines on hover with 2px accent focus ring.
- **View modals** (`.dlg.view-modal`): `top: 24px`, `left: 0; right: 0; margin: 0
  auto; transform: none`, `height: min(680px, calc(100vh - 48px))`,
  `max-height: calc(100vh - 48px)`, `overflow: hidden`, `padding: 0`, a
  flex-column card. `.vm-head` is the fixed title row (`padding: 10px 14px 10px
  18px`, 8px gap, bottom border) with `.dt` taking the remaining width and
  `.vm-action`/`.vm-close` fixed; `.vm-head.title-large .dt` is 20px/700 at
  line-height 1.2 (the Usage modal's emphasized title). Perfil uses the bare
  header variant (`.vm-sr`): the shared title row is replaced by a visually
  hidden `Dialog.Title` carrying the modal's accessible name, while the view
  draws its own right-column header and close X, keeping Escape and focus
  return intact. The content-fit variant `.dlg.view-modal.fit` sets `height:
  auto` with the same `max-height: calc(100vh - 48px)` bound, and its
  `.dlg.view-modal.fit .vm-body` takes `flex: 1 1 auto` so the body sizes to the
  content and scrolls inside when taller than the bound; the plain modal's
  `.vm-body` is `flex: 1 1 0; min-height: 0`, a flex column with `overflow:
  hidden`. The Perfil variant `.dlg.view-modal.profile-wide` adds its own width
  `min(1080px, calc(100vw - 48px))` while Usage and every other view modal keep
  the shared 760px.
- **Perfil master-detail modal** (`.pvmd`): inside the fixed-height
  `profile-wide` view modal, a 260px left column (`.pvleft`, `--surface2`, right
  border) holds the Profiles header (`16px/600` text name, `13px` count, `14px`
  `+ New`), the selectable profile rows and a `Pin` row at the bottom. Each row
  (`.pvrow`) shows the profile name (`15px/600`) and its secondary line (`13px`;
  used and default tags, agent count, fallback state) and carries its own kebab
  menu (`.pvrowmenu`) at the right side of the row, beside the 6px accent dot of
  the selected row; the kebab opens the actions of THAT row's profile, even when
  another profile is selected, and never changes the selection. The selected row
  takes `--tint` with an accent border. The `Pin` row (`14px`) toggles the pin
  view: `aria-pressed='true'` draws the accent border, `--tint` fill and accent
  text, and a second click closes the view back to the selected profile editor;
  there is no separate back control. The right column (`.pvright`, flex column)
  shows either the selected profile editor (`.pve`) or the pin editor view
  (`.pvpins`, scrolling, `20px/700` title and the modal X). The editor keeps its
  header (`.pvefixed`) and footer (`.pvfoot`, `flex: none`) fixed while only the
  middle body (`.pvescroll`, `flex: 1 1 auto; min-height: 0; overflow-y: auto`)
  scrolls. The header has the profile name `20px/700`, an accent `In this chat`
  pill and muted `Default` tag (`12px`) with the approximation as the pill's
  tooltip, and the close X (no kebab: the actions belong to each row of the left
  list); the sub-line (`13px`) counts agents and configured fallback steps. The
  Orchestrator and Controlled engineering switches (`13.5px` options, `12px`
  uppercase headings) share one row (`.pvswitchrow`), followed by the
  Model/Thinking pickers (field values `13.5px`, raw ids `13px`; model pair
  `flex: 1 1 320px`, thinking pair `flex: 0 0 190px`), a `FALLBACK` panel
  (`.pvpanel`, 10px radius, `--surface`, `12px` uppercase heading with a
  right-aligned `+ Add fallback`; per step model `flex: 1 1 0`, thinking
  `flex: 0 0 112px`), a `SUBAGENTS � N` panel with the quiet `Model & thinking`
  note (`12.5px`) and a fixed-layout table (`13.5px` rows, `11.5px` uppercase
  headings; agent column 20%, thinking 120px, tier 72px, model the remaining
  width), and a footer (`.pvfoot`) with `Save stores the profile; applying it is
  a separate action.` (`13px`) at left and `Use in this chat`, `Make default`,
  `Cancel` + accent `Save changes` (`13px`) at right. `Save changes` stores only
  the definition and is disabled while the selected profile's draft is clean or
  invalid; the two apply actions save a valid dirty draft first and then run
  that one apply (disabled when this chat already runs it clean, when it already
  is the default, or while the draft is invalid).

- **Whats-new modal** (`.dlg.whatsnew`): `padding: 0`, `max-height: min(560px,
  calc(100vh - 48px))`, header `20px 24px 14px` over a bottom border, title 16px,
  a version pill (999px, `--tint`, accent, monospace 600 12px, `padding: 4px 8px`)
  and a 12px `--faint` "since" line pushed right. Its language tabs are folder
  tabs: radius `8px 8px 0 0`, `padding: 5px 13px`, 12.5px `--muted`, and the
  selected tab takes `--surface` with `--accent` text and weight 600 while
  sitting 1px lower to cover the separator. Notes paragraphs are `--muted` under
  11px/600 uppercase `--faint` headings (`letter-spacing: 0.06em`), each list
  item marked by a 6px accent dot at 14px gaps, `hr` a dashed rule; actions sit
  in a `14px 24px 20px` footer over a top border with a 12px `--faint` hint
  pushed left.
- **Settings dialog** (`.dlg.settings`, `design/settings-polish/`): a
  `min(860px, calc(100vw - 48px))` card with `padding: 20px 24px`, 16px gaps and
  `--settings-chrome: 180px`; `.settings-body` puts a fixed 184px rail beside the
  pane (`gap: 20px`), has `height: clamp(380px, 60vh, 560px)`, and is bounded at
  `max-height: calc(100vh - var(--settings-chrome))`. `.settings-side` is
  `flex: none; width: 184px; padding: 2px 14px 0 0` with a 1px right border, 14px
  gaps. `.settings-find` is the search field above the rail: 28px tall, 1px
  `--border`, radius 8px, `--surface2`, 9px horizontal padding, a 14px magnifier
  in `--faint`, a 12.5px input that declares its own `padding: 0` (the generic
  `.dlg .field`/input padding would otherwise overflow the 28px box), and
  `border-color` accent plus a 1px accent inset outline at `:focus-within`.
  `.settings-none` is the one `--muted` 12.5px line when a query leaves no entry;
  `.settings-rail-note` is its visually hidden update line.
- **Settings rail**: `.settings-rail` is a 2px-gap column; each tab is 36px,
  `padding: 0 12px`, radius 8px, 13px `--muted` with an 8px glyph gap, a 120ms
  background/color transition, hover `--surface2` + `--text`, selected `--tint` +
  `--accent`, and a 1px inset accent outline on focus. An update `.dot` (6px
  accent, radius 999) sits at the right end (`margin-left: auto`), decoration
  whose words `.settings-rail-note` carry. It is a vertical tablist: one tab
  stop, arrows/Home/End walk it, and the pane it controls is `.settings-pane`.
- **Settings pane**: `.settings-pane` takes the rest, `min-height: 0`,
  `overflow-y: auto`, `display: flex; flex-direction: column; align-items:
  flex-start`, `padding: 4px 12px 24px 4px`, `scrollbar-gutter: stable`, and a
  24px bottom `mask-image` fade (with the `-webkit-` twin) painted with `--text`
  alpha only; its `.pane-body` is a full-width column that fades in with
  `pane-in 120ms ease both`. Heading `h3` 15px/600 (`margin: 0 0 6px`), `.hint`
  12px `--muted` (`margin: 0 0 18px`, `line-height: 1.5`), `.why` 12px
  `line-height: 1.5` (`margin: 0 0 14px`), `.quiet` 12.5px `--muted` (`margin:
  0 0 8px`, `line-height: 1.5`), `.note` 12px `--faint` italic (`margin: 8px 0
  0`, `line-height: 1.5`), `.acts` wraps left-aligned with 8px gaps and `margin:
  16px 0 0`, and `.pane-label` is the visible 12px/600 `--muted` name over a
  control (`margin: 0 0 8px`). `.btn.accent` is the filled accent action (`--bg`
  text, 600, hover `brightness(1.08)`); an `aria-disabled` button keeps its place
  at opacity 0.55 with no hover border change.
- **Settings — About pane**: `.atitle` is a wrapping baseline flex (10px gap),
  `.aname` 13px/600, `.aver` 12px monospace `--faint`; `.agroup` groups facts
  with `margin-top: 16px`, `padding-top: 14px`, a 1px top border; `.afact` is a
  `132px minmax(0, 1fr)` grid at `gap: 0 16px`, `padding: 7px 0`, `dt` 12px/600
  `--muted`, `dd` 12.5px monospace `--text` wrapping anywhere (`.aunknown`
  `--muted`); `.acheck` is 12px `--muted` at `padding: 7px 0 0`; `.alink` is
  accent with a transparent 1px bottom border that turns accent on hover (120ms).
- **Settings — General pane**: `.tool` blocks (`padding: 16px 0 14px`) are
  separated by 1px `--border` top borders, the first with `padding-top: 2px` and
  no rule; `.thead` is a `minmax(0, 1fr) auto` grid at `gap: 0 12px`; `.tname`
  13px/600 monospace, `.tver` 12px monospace `--faint`; `.twhy` is 12.5px
  `--muted` `line-height: 1.55` (`margin-top: 8px`) with inline `code` 12px on
  `--surface2` (radius 4px, `padding: 1px 5px`); `.tcheck` closes the pane at
  `margin-top: 18px`, `padding-top: 14px`, 1px top border, 12px monospace
  `--muted`, its `.btn` pushed right.
- **Settings — Appearance typography**: `.fnt-field` is `margin: 16px 0 0`.
  `.fnt-pill` reads as the composer's quiet pill (12px `--faint`, radius 10px,
  `padding: 3px 6px`, value in `--text`/600) and opens `.fnt-list` downward
  (`top: calc(100% + 4px)`, `left: 0`, `width: 300px`, `padding: 4px`, surface,
  radius 12px, `box-shadow: 0 8px 24px rgba(0,0,0,0.4)`, z 30). `.fnt-opt` is a
  `26px minmax(0, 1fr) 14px` grid (`gap: 8px`, `padding: 6px 8px`, radius 8px,
  12.5px `--text`), hover/active `--surface2`, selected name 600; `.fnt-opt-aa`
  is 15px `--muted`, `.fnt-tick` is a 14px accent stroke check shown only when
  selected. `.fnt-seg` is the house segmented control's taller step: 1px border,
  radius 8px, options `74×52px` at `padding: 6px 4px 7px`, 12.5px `--muted`,
  internal left border, checked fills `--accent` with `--bg` text and 600, focus
  1px `--text` inset outline at offset −2px. `.fnt-pv` previews the sentence on
  `--surface2` (`padding: 12px 14px`, radius 10px, 1px border) with a 1px
  separator (`margin: 10px 0`) and a 12.5px monospace muted path line.
- **Settings — Profiles and Agents**: `.mode` is a wrapping flex action row at
  `padding-bottom: 12px`, `margin-bottom: 14px`, 1px bottom border, `gap: 4px
  10px`; `.mode-label` 12px/600 `--muted`, `.mode-note` 11.5px `--faint` across
  the full row. `.settings-pane .profile` is the one surface card there
  (`--surface2`, 1px border, radius 12px, `padding: 12px 14px`), `.pname` 15px/600
  accent, `.pmark` 12px `--faint`, `.routes` a 4px-gap column, `.pair` baseline
  flex at 8px gaps, `dt` 11px/600 uppercase `--faint` at 0.05em and 92px wide,
  `dd` 12px monospace (`.mono` `--muted`, `.think` accent). `.subtabs` are the
  quiet pair (`padding: 2px`, 1px border, radius 10px, 2px gaps, options
  `padding: 4px 14px`, 12.5px, selected `--tint` + `--accent` + 600 with inset
  1px accent ring, 120ms transition); `.tabpane` is a full-width column.
- **Settings — segmented controls** (`.settings-pane .seg`): one 1px `--border`
  shared by its options at radius 8px; options are `padding: 5px 12px` at 12.5px
  `--muted`, hover `--surface2`, checked fills `--accent` with `--bg` text and
  600, keyboard focus a 1px `--text` inset outline.
- **Agent table** (`.settings-pane .agents`): width 100%, border-collapse
  collapse, 13px; headers 11px/600 uppercase `--faint` (`letter-spacing: 0.05em`,
  `padding: 4px 8px 8px`, bottom border), cells `padding: 5px 8px`; `.agent`
  column `--text` 150px wide, `.model` monospace 12px `--muted` with ellipsis and
  `max-width: 0`, `.effort` right-aligned 64px in monospace 12px `--muted`; rows
  highlight their `td` on hover and `focus-within` with `--surface2`.
- **Provider rows** (`.settings-pane .providers` / `.provider`): NOT a card —
  a full-width list with `padding: 0`; each row is a wrapping baseline flex at
  `gap: 4px 10px`, `padding: 8px 0`, separated by a 1px `--border` top border.
  `.provider-name` is monospace 12.5px `--text`; the state is a `.tag`; the
  `.reason` is `flex-basis: 100%`, 12px `--faint` (and 12px `line-height: 1.5`
  inside `.urow`).
- **Update rows** (`.settings-pane .urows` / `.urow`): a plain run, not a card
  (`margin: 4px 0 0`, `padding: 0`); each row is a wrapping baseline flex at
  `gap: 4px 10px`, `padding: 8px 0`, separated by a 1px `--border` top border;
  `.headline` 13px/600, `.urow` carries `.mono` 12px `--muted`, `.versions` is a
  12px monospace `--faint` line at `margin: 12px 0 0`, `.gate` a radius-10px
  `--tint` band at `margin: 10px 0 0`, `padding: 8px 12px`, 12px `--muted`,
  `line-height: 1.5`; the `.card.ext` block after `.card.updates` is separated by
  `margin-top: 18px`, `padding-top: 16px`, a 1px top border.
- **Usage pane** (`.settings-pane .ucards` / `.ucard`): one rounded card per
  provider in a 12px-gap column; each `.ucard` is `width: 100%`, `--surface2`,
  1px `--border`, radius 14px, `padding: 14px 16px`. `.ucard-head` is a
  space-between 12px-gap flex (`margin-bottom: 10px`) with `.uname` 14px/700
  `--text` ellipsized and `.uplan` 12px `--muted` right-aligned nowrap; an
  optional `.ubadge` is an 11px/600 pill (`padding: 3px 9px`, radius 999,
  `color-mix(in srgb, var(--danger) 18%, transparent)` fill, `--danger` text).
  `.uwindows` stacks rows with 8px gaps; `.uwindow` is a `96px minmax(0, 1fr)
  auto` grid at `gap: 0 12px`, 12.5px `--text` at `line-height: 1.4`; `.ulabel`
  is 12.5px `--muted` ellipsized; `.ubar` is a 6px radius-999 `--border` track
  with a `min-width: 4px`, radius-999 `--accent` fill (`.ubar.danger i`
  `--danger`); `.ushare` is an inline-flex baseline right-aligned tabular group
  with `.upercent` 12px/600 `--text` (`.reached` `--danger`) and `.ureset` 12px
  `--muted`.
- **Theme cards** (`.tc-grid` / `.tc`): three equal columns at 12px gaps, always.
  Each `.tc` is a button with `padding: 8px`, 1px `--border`, radius 10px,
  transparent fill, `--muted` text, 8px gaps; hover `--surface2`,
  `aria-pressed='true'` takes an accent border and `--tint` fill, focus a 1px
  inset accent outline at offset −1px, 120ms border/background transition. Its
  `.tc-shot` is the miniature: `padding: 8px`, 1px `--border`, radius 7px,
  `background: var(--bg)`, monospace 10px at line-height 1.4, 8px gaps, carrying
  its own `data-theme` so every colour in it is that theme's token (prompt
  `--accent`, `--text`, `ok` `--success`, path `--muted`); `.tc-dot` is 6px of
  `var(--dot)` (7 per card, `danger warning success accent muted faint text`),
  `.tc-name` is 12px ellipsized, and `.tc-check` is a 13px accent stroke check
  (`stroke-width: 2.4`) on the chosen one.
- **Tags** (`.tag`): 11px/600 pill, `padding: 3px 8px`, radius 999,
  `1px solid currentColor`; tone from `.ok` `--success`, `.warn` `--warning`,
  `.quiet` `--muted`, `.bad` `--danger`. The same tag rules are scoped under
  `.settings-pane .tag` with `white-space: nowrap`.
- **Status panel** (`status-panel` S1/S13): `.app.panelopen` adds the
  `var(--status-w, 320px)` third column (resizable 280–560, default 320); the chat
  keeps `minmax(0, 1fr)`. Tab counts
  (`.sp-tab-count`) are pill badges: `min-width: 15px`, `height: 15px`,
  `padding: 0 3px`, radius 999, `--surface2` fill, `--muted` 10px/600 tabular
  text, 120ms color/background transition; `.sp-tab-count-on` fills `--accent`
  with `--bg` text and weight 700. `.sp-tab-tip` is the folded row's hover/focus
  bubble: absolute below the tab (`top: calc(100% + 6px)`), centered, z 5,
  `max-width: 320px`, `padding: 5px 9px`, 1px `--border`, radius 8px,
  `--surface2`, `--shadow`, 11.5px/600 `--text`, nowrap, pointer-events none,
  shown only for folded tabs on hover or keyboard focus. Folded
  `.sp-tabs.sp-folded button[role='tab']` switches to a row layout with 6px gap
  and clips `.sp-tab-label` to a 1px visually hidden word (kept in the accessible
  name).
- **Welcome dashboard**: `.home` centres a `min(960px, 100%)` `.home-shell` grid
  (`1.1fr / 0.9fr`): a left `.home-hero` (rose, uppercase eyebrow, title, workspace
  line, primary `Nuevo workspace`-style action plus secondary `Agregar workspace`,
  reason line when the folder is gone) and a right `.home-side` of `.home-card`
  surfaces (`--surface`, 1px `--border`, radius 14px) for recent chats and other
  workspaces. Under 820px it stacks and centres the hero. The composer folder chip
  is a `.folder-btn` button that opens the native folder picker (`add_workspace`).
- **Welcome / first run**: the missing-shell screen — `.welcome` is a centred,
  scrollable full-window flex (`padding: 24px`); `.welcome-card` is
  `min(820px, 100%)` on `--surface` with a 1px `--border`, radius 16px,
  `padding: 32px 36px`; h1 26px (`margin: 0 0 12px`), h2 16px with a 10px glyph
  gap; `.welcome-intro` `margin: 0 0 20px` `--muted`; `.welcome-found` is a
  radius-10px bordered strip (`padding: 12px 16px`, `margin-bottom: 20px`);
  `.welcome-path` is 12.5px monospace `--muted`; `.welcome-go` is the
  accent-filled 10px-radius action (`padding: 10px 14px`, 600, hover
  `brightness(1.08)`) with a quiet transparent `.welcome-quiet` variant, 0.6
  opacity when disabled; `.welcome-skip`/`.welcome-applying` are 13px
  `--faint`/`--muted` lines at `margin: 18px 0 0`. The install wait draws a 4px
  radius-999 `--border` track with a 32 % accent `.install-progress-bar`
  travelling it for 1.6s, `.welcome-elapsed` 13px `--muted`,
  `.install-actions` at 12px gaps, `.install-hint` 13px `--muted`, and
  `.install-failed` is a 1px `--danger` radius-10px card (`padding: 12px 16px`)
  with 12px `--muted` pre text.
- **Focus**: `:focus-visible { outline: 2px solid var(--accent); outline-offset:
  2px }` globally; inside rails, subtabs, folder tabs, theme cards and the font
  picker a 1px accent outline at offset −1/−2px; segmented radios and `.fnt-seg`
  take a 1px `--text` inset outline at offset −2px; session-mode options/buttons
  and dialog controls keep the global 2px ring; the settings search field draws
  an accent border plus 1px accent inset outline on `:focus-within`.
- **Scrollbars**: 10px, transparent track, thumb in `--border` at radius 999 with
  a 2px transparent border, hover `--faint`; arrow buttons removed; webkit-only
  rules, so `scrollbar-width`/`scrollbar-color` are never set on desktop. Phone
  `.pwa-chips` and `.pwa-wslist` hide their scrollbars (`scrollbar-width: none`;
  chips also `::-webkit-scrollbar { display: none }`) and use touch scrolling;
  the phone thread and list never scroll sideways (`overflow-x: hidden`).
- **Accessibility**: color never carries meaning alone (numbers, words or icons
  repeat it); `[hidden]` is `display: none !important`; `.vh` and phone
  `.pwa-vh`/`.pwa-sr` are the screen-reader-only classes (`clip-path:
  inset(50%)`);
  `.settings-rail-note` and folded `.sp-tab-label` are clipped to a pixel
  instead of hidden; the skip link sits off-screen at `--accent`/`--bg` (radius
  6px, `padding: 6px 10px`) and lands at `left: 8px` on focus; `aria-disabled`
  (not `disabled`) is used where a reason line must stay reachable; every motion
  rule has a `prefers-reduced-motion` counterpart.

## Phone PWA geometry and component rules

Source: `apps/desktop/phone/src/phone.css` (read-only). All colours come from
`theme.css`'s `data-theme` blocks above; phone-only surfaces use `color-mix()` of
those tokens and fixed shadows.

- **Frame** — `html, body { height: 100%; margin: 0 }`, `body` at 15px/1.5
  `--bg`/`--text` with `overscroll-behavior: none`; `#app` is `100dvh`.
  `.pwa-app` is a flex column at `100dvh` with `padding-top: var(--pwa-top)`,
  `padding-bottom: var(--pwa-bottom)` and
  `padding-left/right: env(safe-area-inset-left/right, 0px)`. `.pwa-vh` and
  `.pwa-sr` are the clipped screen-reader classes (`clip-path: inset(50%)`).
- **Header** (`.pwa-top`): flex, 10px gap, `padding: 16px 16px 10px`, no bottom
  border. `.pwa-back` is a 44×44 target (`margin-left: -10px`, radius 10px,
  transparent, `--accent`, hover `--surface2`, 22px stroke-2.2 glyph); `.pwa-bell`
  is a 44×44 quiet `--muted` target (radius 10px, 21px stroke-2 glyph) with a 7px
  `--success` `.pwa-bell-dot` at `top/right: 11px`, 2px `--bg` border; `.pwa-new`
  is the same 44×44 target in `--accent` (22px stroke-2.2 plus glyph); `.pwa-hd`
  takes the rest; `.pwa-title` is 18px/700 ellipsized (`.small` 16px/600);
  `.pwa-ctx` is 12px `--faint` ellipsized at `margin: 1px 0 0`; `.pwa-live i` is
  a 7px `--success` dot; `.pwa-online` is a `gap: 4px`, `padding: 4px 8px`,
  12px/500 `--muted` chip with an 8px `--success` `.pwa-online-dot` (turns
  `--warning` while `.reconnecting`).
- **Warning band and spinner** (`.pwa-band`): flex, 8px gap, `padding: 6px 16px`,
  `background: color-mix(in srgb, var(--warning) 12%, transparent)`, 1px bottom
  border `color-mix(in srgb, var(--warning) 35%, transparent)`, `--warning`
  12.5px; `.pwa-band-note` `--muted`; its `.pwa-spin` is 11px with a 1.5px
  warning border and transparent top. The phone's one spinner (`.pwa-spin`) is
  13px with a 2px `--accent` border and transparent top, turning with
  `tc-spin 900ms linear infinite`; reduced motion stops it.
- **View switch** (`.pwa-seg`): flex at `margin: 10px 16px`, `padding: 3px`,
  `--surface`, 1px `--border`, radius 12px; `.pwa-sg` options are `min-height:
  44px`, centered, 6px gap, radius 9px, transparent, 14px/600 `--muted`; selected
  `--tint` + `--accent`. `.pwa-n` is an accent count badge (`min-width: 18px`,
  `height: 18px`, `padding: 0 5px`, radius 999, `--accent` fill, `--bg` text,
  11px/800). `.pwa-view` is the `flex: 1 1 0; min-height: 0; overflow: hidden`
  stack of Chat, Tareas and Agentes; `.pwa-view[hidden]` is `display: none`.
- **Inbox** (`.pwa-list` / `.pwa-inbox` / `.pwa-box`): `.pwa-list` is the
  screen's only vertical scroll box (`flex: 1`, `min-height/width: 0`,
  `overflow-y: auto`, `overflow-x: hidden`, touch scrolling). `.pwa-inbox` pads
  `0 16px 24px`. `.pwa-box` is a block column, `margin: 0 0 24px`, transparent fill,
  no border, radius 16px, `overflow: hidden` (`.need` adds no border or shadow);
  `.pwa-bh` is a space-between 12px/600 uppercase heading (`letter-spacing:
  0.06em`, `padding: 0 4px`, `--muted`; warning when `.need`, accent when
  `.pwa-group-working`, text when `.pwa-group-new`); `.pwa-c` is a 12px/500
  tabular count. `.pwa-chat` is a flex stretch `--surface` card, `margin-top:
  8px`, radius 16px (`.held` `--surface2`); `.pwa-open` is the button face
  (`min-height: 64px`, `padding: 12px 0 12px 12px`, 12px gap, active `--surface2`
  with `16px 0 0 16px` radius). `.pwa-mk` is 22×22; markers are 8px `.pwa-dot`
  (`.pwa-dot-need` warning, `.pwa-dot-new` accent, `.pwa-dot-open` 1.5px
  `--muted` ring) and 16px `--accent` stroke `.pwa-work`; `.pwa-t` is 15px/600
  ellipsized at line-height 1.35; `.pwa-s` is 14px/1.35 `--muted` (text when
  `.pwa-group-new`); `.pwa-folder` is 12px/1.35 `--muted` at `margin-top: 6px`;
  `.pwa-ago` is 12px tabular `--muted` at `margin-top: 2px` (warning/accent on
  need/working groups). `.pwa-more` is the always-visible 44×44 options target
  (radius 10px, `--faint`, hover `--surface2` + `--text`); `.pwa-anchor` wraps
  it and `.pwa-bubble` is the absolute label pill above
  (`bottom: calc(100% + 4px)`, z 4, `padding: 6px 12px`, radius 999,
  `--surface2`, 13px/600/1.2, `0 6px 18px rgba(0, 0, 0, 0.5)`), right-aligned on
  the last anchor.
- **Thread** (`.pwa-thread-wrap` / `.pwa-scroll` / `.pwa-thread`): the wrapper is
  relative, flex, `min-width/height: 0`, `overflow: hidden`; `.pwa-scroll` is the
  thread's one scroll box (`overflow-y: auto`, `overflow-x: hidden`, relative,
  touch scrolling, `min-width: 0`); `.pwa-thread` is a 14px-gap column with 16px
  padding. `.pwa-u` is a right-aligned user bubble (`max-width: 85%`, `padding:
  9px 14px`, `--tint`, radius `16px 16px 4px 16px`, `line-height: 1.45`) with
  `.ut` pre-wrapped anywhere; `.pwa-a` is plain text at `line-height: 1.55`.
  Reused `.tool-card` and `.think-row` stay `min-width: 0; max-width: 100%`; on
  the phone the thread `.md` wraps `anywhere`, `.md pre` caps at 100%, and
  `.md table` is a block scroll box inside its own frame (cells keep
  `overflow-wrap: normal`). `.pwa-drop`/`.pwa-sub` are 12.5px `--faint`
  (`.pwa-sub` pads `12px 16px 0`); `.pwa-empty` is centered 13px `--muted` at
  `margin: 16px`, `padding: 28px 8px`, and in the inbox it takes `margin: 0 0
  24px`, `padding: 24px 0`, 14px/20px `text-wrap: pretty`. `.pwa-pill` is the
  floating 44px-high jump pill: absolute, centered 12px from the bottom,
  `padding: 0 18px`, radius 999, `--accent`/`--bg`, 13.5px/700, `box-shadow: 0 6px
  18px rgba(0, 0, 0, 0.45)`.
- **Composer dock** (`.pwa-dock` / `.pwa-entry`): `.pwa-dock` is `flex: none`,
  `padding: 8px 12px 6px`, 1px top border, `--surface`; inside `.pwa-sheet` it
  drops the padding, top border and background. `.pwa-entry` is a flex row of the
  draft and one action (`align-items: flex-end`, 6px gap, `min-width: 0`,
  `padding: 6px`, transparent 1px border, radius 16px, `--surface2`); focus-within
  turns the border `--accent`. `.pwa-clip` is the 44×44 round quiet clip target
  (`--muted`, hover `--surface2` + `--text`, 21px stroke-2 glyph). `.pwa-strip`
  holds attachments (`gap: 8px`, `padding: 2px 2px 10px`, `overflow: hidden`):
  `.pwa-thumb` is 64×64 radius 12 with the `linear-gradient(135deg, #2a3446,
  #1c222b)` fallback and a 10px label over `color-mix(in srgb, var(--bg) 72%,
  transparent)`; `.pwa-doc` is a 64px-high, 150–170px card (`padding: 8px 30px 8px
  10px`, radius 12, `--surface2`, border, 15px/600 name and 11.5px `--faint`
  size); `.pwa-x` is a 24×24 round remove at `top/right: 4px`
  (`rgba(14, 17, 22, 0.85)`), `.pwa-prog` a 3px `--border` track with `--accent`
  fill, `.pwa-bad` turns the border `color-mix(in srgb, var(--danger) 55%,
  transparent)`, and `.pwa-tiles` is a 3-column, 8px-gap grid of radius-16px
  `--surface2` `.pwa-tile` buttons (12px padding, 13px/600, 24px accent stroke
  icon, hover `color-mix(in srgb, var(--surface2) 70%, var(--border))`). `.pwa-ta`
  is `flex: 1; min-width: 0`, 32px min-height to 132px max-height, `padding: 6px
  0`, transparent, inherited 15px, `line-height: 1.4`, `resize: none`,
  `overflow-y: hidden` (shown only when `.pwa-ta-full` overflows), faint
  placeholder, focus-visible outline none. `.pwa-sendb`/`.pwa-stopb` are 44×44
  round targets (radius 50%): `.pwa-sendb` `--accent`/`--bg` (disabled
  `--surface2`/`--muted` opacity 0.5, 20px stroke-2.4 glyph; its `.pwa-spin`
  border `--bg`), `.pwa-stopb` `color-mix(in srgb, var(--danger) 16%,
  transparent)` with a 12px radius-3px `--danger` square (disabled opacity 0.4).
  `.pwa-hint`/`.pwa-note` are 12px/1.4 `--faint` at `margin: 4px 4px 0`;
  `.pwa-note` is `--warning`; `.pwa-note-warn` is a 13px/1.45 `--warning` flex
  line at 8px gaps.
- **New-chat sheet** (`.pwa-lbl`, `.pwa-wsbtn`, `.pwa-picker`, `.pwa-search`,
  `.pwa-wslist`, `.pwa-menu`): `.pwa-lbl` is 12px/600 `--muted` uppercase at
  `0.06em`, `margin-top: 4px`; `.pwa-wsbtn` is a full-width 48px-min
  `--surface2` radius-16 button (`padding: 12px`, 8px gap, 15px/600 label,
  accent icon, muted `.pwa-wschev` rotating 180deg over 120ms ease-out);
  `.pwa-picker` is a 4px-gap `--surface2` radius-16 column (`padding: 8px`);
  `.pwa-search` is 36px-min, `padding: 6px 8px 6px 32px`, radius 12, `--bg`,
  14px, muted placeholder, accent `0 0 0 1px` ring on focus-visible;
  `.pwa-wslist` is a 2px-gap, 160px-max scroll list (`scrollbar-width: none`);
  `.pwa-ws-row` is 44px-min, `padding: 0 10px`, radius 12, 14px, hover/checked
  `--surface`, accent `.pwa-check` at the right; `.pwa-menu` is an 8px-gap
  column with 17px/600 title, 12px `--muted` subtitle and 18px stroke-2 option
  icons.
- **Question zone** (`.pwa-ask`): `flex: 0 1 auto`, `min-height: 0`, `padding:
  12px 14px 14px`, 1px top border `color-mix(in srgb, var(--warning) 55%,
  transparent)`, `--surface`, `box-shadow: 0 -10px 24px rgba(0, 0, 0, 0.35)`,
  `max-height: 60dvh`, `overflow-y: auto`, `overscroll-behavior: contain`.
  `.pwa-ask-k` is 11.5px/700 uppercase `--warning` at 0.06em; `.pwa-ask-n` is its
  6px-indented `--muted`/500 count; `.pwa-ask-q` is 16px/600 at `line-height:
  1.4`; `.pwa-ask-m` is 13.5px/1.5 `--muted`. `.pwa-opts` stacks 8px gaps at
  `margin-top: 12px` (`.pwa-row` lays them in a row with equal `.pwa-opt`
  children); `.pwa-opt` is a 48px-min target (`padding: 0 16px`, radius 16px,
  `--surface2`, weight 600, disabled opacity 0.6); `.pwa-pri` fills `--accent`
  with `--bg` text 700; `.pwa-dan` uses `color-mix(in srgb, var(--danger) 18%,
  transparent)` fill and `--danger` text 700; `.pwa-field` is full width, 44px
  min, `margin-top: 12px`, `padding: 11px 14px`, 1px `--accent` border, radius
  12px, `--bg`, `--text`.
- **Stop sheet and editor** (`.pwa-scrim` / `.pwa-sheet` / `.pwa-full`): a
  full-screen `rgba(0, 0, 0, 0.5)` scrim; `.pwa-sheet` is fixed to the bottom
  edge, a 16px-gap column, `max-height: 88%`, `overflow-y: auto`, `padding:
  12px 16px calc(24px + var(--pwa-bottom))`, no top border, radius `20px 20px 0
  0`, `--surface`. `.pwa-grip` is 40×4 `--border` radius 999 (`margin: 0 auto
  4px`); `.pwa-sheet-t` 17px/600, `.pwa-sheet-p` 14px/1.55 `--muted`;
  `.pwa-sheet .pwa-opt` is full-width centered. `.pwa-full` is fixed inset 0, a
  10px-gap column, `padding: calc(12px + var(--pwa-top)) 14px calc(14px +
  var(--pwa-bottom))`, `--bg`; `.pwa-full-t` is 17px/600 at `line-height: 1.35`;
  `.pwa-full-a` takes the rest (`padding: 12px 14px`, 1px `--border`, radius
  14px, `--surface`, `--text`, `line-height: 1.5`, `resize: none`, focus border
  `--accent`).
- **Agents** (`.pwa-group` / `.pwa-card` / `.pwa-asked`): group labels are 12px/
  600 uppercase `--faint` at 0.05em (`margin: 14px 16px 4px`); `.pwa-card` is a
  full-width-minus-32px button at `margin: 10px 16px 0`, `padding: 12px 14px`,
  1px `--border`, radius 14px, `--surface2`, active border `--accent`;
  `.pwa-card-top` is an 8px-gap flex with `.pwa-mark`, a 600 ellipsized
  `.pwa-nm`, `.pwa-meta` (12.5px `--faint`, `margin-top: 4px`) and `.pwa-step`
  (monospace 12.5px `--muted`, `margin-top: 6px`, ellipsized). `.pwa-asked` is
  the prompt card (`padding: 10px 12px`, 1px border, radius 12px, `--surface`)
  with an 11px/600 uppercase `--faint` title at 0.05em and 13px/1.45 `--muted`
  pre-wrap anywhere body.
- **Workspace chips** (`.pwa-chipwrap` / `.pwa-chips` / `.pwa-chip`): a
  header-bottom strip (`border-bottom: 0`) with an 8px-gap, `padding: 0 16px
  12px` horizontal-only scroller (`scrollbar-width: none`, webkit scrollbar
  hidden); chips are 44px-min pill buttons (`padding: 0 16px`, border 0, radius
  999, `--surface`, 13px/600 `--muted`), pressed `--tint` + `--accent` with no
  border. `.pwa-cl` ellipsizes at `max-width: 12em`; `.pwa-cd` is a 7px
  `--warning` dot; `.pwa-fade` is a 22px right-edge gradient from transparent to
  `--bg`; `.pwa-ws` text is `--muted`.
- **History** (`.pwa-histrow`, `.pwa-hscreen`, `.pwa-hsearch`, `.pwa-saved`,
  `.pwa-foot`): the inbox's closing row is a 56px-min `--surface` radius-16
  button (`width: 100%`, `margin: 0`, `padding: 12px 16px`, 12px gap, hover
  `--surface2`); `.pwa-hist` is a 1.8-stroke glyph; `.pwa-ht` 600; `.pwa-hn` is
  13px/600 `--faint` pushed right; `.pwa-chev` is an 18px `--faint` stroke-2
  chevron. The history screen has `.pwa-hscreen` flex column, `.pwa-hhead`
  `--bg`; `.pwa-hsearch` is a 44px-min radius-999 `--surface` search pill
  (`margin: 0 16px 12px`, `padding: 0 14px`, 8px gap, muted icon, 14px input,
  accent `0 0 0 1px` ring on focus-within); `.pwa-hists` pads `8px 16px 24px`
  (boxes flush, empty rows 24px); `.pwa-saved` is a `--surface` radius-16 row
  (`padding: 16px`, 12px gap, hover `--surface2`, 8px between rows) with a
  12px/500/16px tabular `--muted` count; `.pwa-foot` is 12px `--faint` on
  `padding: 10px 16px 12px` with a top border.
- **Read-only transcript, limit card and loading** (`.pwa-quick`, `.pwa-plain`,
  `.pwa-limit`, `.pwa-skrow`, `.pwa-load`): `.pwa-quick` is a radius-12
  `--surface` strip (`margin: 4px 16px 0`, `padding: 0 12px`, 8px gap) with a
  12px/500/16px `--muted` label and a 44px-min accent 12px/600
  `.pwa-quick-load` (disabled opacity 0.55); `.pwa-plain` is a dashed 1px
  `--border` radius-14px `--surface` block at `margin: 16px`, `padding: 16px`
  (h2 15px/1.4, p 13.5px/1.5 `--muted`); `.pwa-limit` centres a `padding: 24px
  16px` column, `.pwa-limit-card` is a `--surface` radius-20px `padding: 24px`
  column at 12px gaps, `.pwa-limit-ic` a 44×44 `--surface2` accent circle,
  heading 17px/600/22px at −0.1px, body 14px/20px `--muted` at `max-width: 32ch`,
  and `.pwa-limit-act` a 44px-min radius-999 accent pill (14px/600, disabled
  opacity 0.55). `.pwa-skrow` is a 60px-min flex (`padding: 14px 16px`, 12px
  gap); `.pwa-sk` bars are `--surface2` 11px high radius 6px (`.pwa-g` 22×22
  circle, `.pwa-t` 58% wide, `.pwa-m` 9px high at `margin-top: 9px`, `.pwa-a`
  26×9 pushed right). Bars pulse (`pwa-pulse 1400ms ease-in-out infinite`, 50%
  opacity 0.5) only under `prefers-reduced-motion: no-preference`. `.pwa-load` is
  a 24px-gap scroll column (`padding: 16px 16px 24px`) with a centered 12px/500
  status line, `.pwa-spin` at 16px, 44px-high user-bubble skeleton blocks
  (`.pwa-skb`, `max-width: 75%`, radius `16px 16px 4px 16px`) and 16px
  `--surface` line bars; `.pwa-dock.pwa-off .pwa-entry` is opacity 0.75 and its
  disabled controls use `--muted`.
- **Dormant composer, refusal and splash** (`.pwa-dock.pwa-warn`, `.pwa-refuse`,
  `.pwa-act`, `.pwa-said`, `.pwa-toast`, `.pwa-splash`): a warning dock's top
  border is `color-mix(in srgb, var(--warning) 55%, transparent)`; `.pwa-refuse`
  is a 10px-gap flex at `margin: 2px 2px 12px` with a 14.5px/1.45 sentence and a
  20px `--warning`/`--bg` "!" circle (`.pwa-ic`, 13px/800); `.pwa-act` is the
  48px-min full-width primary action (`padding: 0 14px`, 1px `--accent`, radius
  14px, `--accent`/`--bg`, 16px/700, 9px gap; disabled opacity 0.55);
  `.pwa-ghost` turns it into the quiet `--surface2`/`--text` 15px/600 variant;
  an entry box adjacent to an action takes `margin-top: 12px`. `.pwa-said` is
  the one-line live region (`padding: 7px 16px`, 1px bottom border, `--tint`,
  12.5px/1.4 `--text`); `.pwa-toast` is the floating 40px-min pill above the dock
  (`bottom: calc(104px + var(--pwa-bottom))`, centered, `padding: 10px 16px`, 1px
  `--border`, radius 999, `--surface2`, 13px/600, `box-shadow: 0 6px 18px rgba(0,
  0, 0, 0.5)`). The splash (`.pwa-splash`) is a fixed inset-0 z-1000 flex column
  (`gap: clamp(18px, 4vh, 34px)`, `padding: max(24px, env(safe-area-inset-top,
  0px)) 24px max(24px, env(safe-area-inset-bottom, 0px))`, `--bg`, `--text`,
  `opacity: 1`, `transition: opacity 250ms ease-out`, pointer-events none), with
  `.pwa-splash-rose` at `clamp(120px, 34vw, 168px)` (drop-shadow accent 28%,
  `pwa-splash-bloom` 760ms cubic-bezier(0.22, 1, 0.36, 1) backwards),
  `.pwa-splash-word` `min(300px, 78vw)`, and `.wm-cell`/`.wm-shadow` recoloured
  `--rose` / rose 24% with `pwa-splash-type` / `pwa-splash-shadow` 270ms ease-out
  `calc(var(--d) * 0.55)` backwards; `.pwa-splash-out` is opacity 0.
- **Notification sheet** (`.pwa-notif-*`, `.pwa-toggle`, `.pwa-offer-*`,
  `.pwa-steps`, `.pwa-tiny`): `.pwa-notif-head` is a space-between 12px-gap flex;
  `.pwa-notif-title` is an 8px-gap flex with a 10px `.pwa-notif-dot` (`--muted`,
  `--success` when `data-on='true'`); `.pwa-toggle` is a 48×28 radius-999
  `--surface2` switch (`padding: 4px`, `--accent` when pressed, disabled opacity
  0.6) whose 20px `--muted` `.pwa-toggle-thumb` turns `--bg` and translates 20px
  over 120ms ease-out. `.pwa-offer-h` is a 10px-gap flex with a top-2px icon;
  `.pwa-offer-t` is 15px/600; `.pwa-offer-p` is 13.5px/1.5 `--muted` at `margin:
  4px 0 0`; `.pwa-offer-err` is 12.5px/1.45 `--danger` at `margin: 8px 0 0`.
  `.pwa-steps` is a 6px-gap grid (`margin: 10px 0 0`, `padding: 0`, `list-style:
  none`, `counter-reset: pwa-step`); each `li` is a `22px 1fr` grid with 6px gap,
  13.5px/1.45 `--muted`, and its `li::before` is a 20×20 round counter
  (`counter-increment: pwa-step`, `content: counter(pwa-step)`, radius 50%,
  `--tint` fill, `--accent` text, 11px/700). `.pwa-tiny` is 12px/1.45 `--faint`
  at `margin: 10px 0 0`.
- **Tasks tab** (`.pwa-tasks` / `.pwa-task-*` / `.pwa-todo-*`): `.pwa-tasks`
  pads `4px 16px 24px`; `.pwa-task-sum` is an 8px-gap column; `.pwa-task-head`
  is a 12px-gap flex with a 16px/700 tabular `.pwa-task-n` and a 6px radius-999
  `--surface2` `.pwa-task-bar` whose `--accent` fill is radius 999;
  `.pwa-task-counts` is a 12px/16px `--muted` line. `.pwa-todo-section` blocks
  sit at `margin-top: 18px`; `.pwa-todo-group` is 11.5px/700 uppercase `--muted`
  at 0.06em (`margin: 0 0 8px`); `.pwa-todo-list` is an 8px-gap column
  (`margin: 0`); each `.pwa-todo-item` is a `--surface` card (`padding: 12px
  14px`, 1px `--border`, radius 12px); `.pwa-todo-title` is a flex-start 8px-gap
  15px/20px 600 `text-wrap: pretty` line with a 16px-wide `.pwa-todo-mark`
  (15px/20px; `--faint` at rest, `--success` done, `--accent` in-progress,
  `--warning` blocked) and `.pwa-todo-text` wrapping anywhere; `.pwa-todo-note`
  is 12.5px/17px tabular `--faint` at `margin: 4px 0 0 24px`; `.pwa-sr` is the
  screen-reader-only class and `.pwa-task-truncated` is 12px/16px `--faint` at
  `margin: 12px 0 0`.
