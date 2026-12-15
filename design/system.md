# gentle-desk design system

Synced 2026-12-15 from `apps/desktop/src/theme.css` (every color, shadow and row
token, all six theme blocks), `apps/desktop/src/app.css` (layout tokens,
typography, geometry, motion, component rules) and
`apps/desktop/phone/src/phone.css` (the phone PWA's own tokens, geometry,
component rules). Values are recorded exactly as the sources declare them; nothing
invented.

Sources read, and never edited: `apps/desktop/src/theme.css`,
`apps/desktop/src/app.css`, `apps/desktop/phone/src/phone.css`. Three component
rules are cited to the file that owns them (`apps/desktop/src/helpers/HelperThread.svelte`
for the helper stop square, `apps/desktop/src/settings/ThemeCards.svelte` for
`--dot`, `apps/desktop/src/brand/WordMark.svelte` for `--d`).

Changes in this sync (2026-12-15, Web Push, after commit c0ce903): in
`apps/desktop/phone/src/phone.css`, `.pwa-seg` now takes `margin: 10px 16px`
(was `10px 16px 0`) so the view switch keeps the same 10px gap above and below,
and the notification offer card is new: `.pwa-offer` with its `.on`/`.warn`
borders, `.pwa-offer-h`/`-t`/`-p`/`-err`, the numbered `.pwa-steps` list and
`.pwa-tiny`. No new custom properties or theme tokens: `phone.css` still
declares only `--pwa-top` and `--pwa-bottom`. Everything below from the
previous sync still holds.

Changes in the previous sync (2026-12-15, c0ce903): `--settings-chrome` is now `180px`
(was `200px`); the Settings dialog is `min(860px, calc(100vw - 48px))` with
`padding: 20px 24px` and `gap: 16px` (was 680px / 18px / 14px); the settings rail
entries are 36px with `0 12px` padding; theme cards use 12px gaps, 8px padding and
a 10px miniature; provider and update rows are plain hairline-separated runs, not
cards; `.usage-provider` and the old `.tpl` / `--swatch` theme-picker tokens are
gone. New in `app.css`: `--chrome-row-h`, `--ucols`, the status-panel column and
tab counts, the Appearance typography controls, the About and General panes, and
voice dictation. New in the system: `apps/desktop/phone/src/phone.css` — the phone
PWA tokens, geometry and component rules, grouped under "Phone PWA" below.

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
| `--chrome-row-h` | `52px` (`48px` under `@media (max-width: 900px)`) | the ONE height of the chat header and the status panel's tablist, so their bottom borders share a line | `apps/desktop/src/app.css` (`:root`, `@media (max-width: 900px)`) |
| `--settings-chrome` | `180px` | what the Settings card's own title and Close row take out of the window, so `.settings-body` can be bounded at `calc(100vh - var(--settings-chrome))` | `apps/desktop/src/app.css` (`.dlg.settings`) |
| `--row-h` | `34px` | one sidebar tree row | `apps/desktop/src/theme.css` |

## Component-scoped properties

Custom properties the app's code sets on an element; none has a fixed value in
CSS.

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--dot` | set per dot (`var(--dot)`) | one 6px palette dot of a theme card, `.tc-dot` | `apps/desktop/src/app.css`, set by `apps/desktop/src/settings/ThemeCards.svelte` |
| `--d` | set per cell, a delay in ms | stagger of the wordmark's typing animation, `.wm-cell`/`.wm-shadow` | `apps/desktop/src/app.css`, set by `apps/desktop/src/brand/WordMark.svelte` |
| `--mono` | read with a fallback, never declared (`var(--mono, ui-monospace, SFMono-Regular, 'Cascadia Mono', Consolas, monospace)`) | the monospace stack of `.mode-fail code` | `apps/desktop/src/app.css` |
| `--ucols` | `96px minmax(0, 1fr) 46px 112px` | the four columns of every Usage window row (label, bar, share, reset), written once on `.settings-pane .usecs` | `apps/desktop/src/app.css` (`.settings-pane .usecs`) |

## Phone PWA tokens (`apps/desktop/phone/src/phone.css`)

The phone PWA draws with the desktop's own tokens: `phone.css` is loaded after
`theme.css`'s tokens are active, and the six `data-theme` blocks above colour the
phone exactly as they colour the window (all 14 theme tokens apply unchanged).
`phone.css` declares only two custom properties of its own — the safe-area floors:

| Token | Value | Usage | Source |
| --- | --- | --- | --- |
| `--pwa-top` | `4px`; `max(env(safe-area-inset-top, 0px), 4px)` under `@supports (padding: env(safe-area-inset-bottom))` | top padding of `.pwa-app`; also added to `.pwa-full`'s top padding | `apps/desktop/phone/src/phone.css` |
| `--pwa-bottom` | `20px`; `max(env(safe-area-inset-bottom, 0px), 20px)` under `@supports (padding: env(safe-area-inset-bottom))` | bottom padding of `.pwa-app`; also added to `.pwa-sheet`, `.pwa-full` and `.pwa-toast` offsets | `apps/desktop/phone/src/phone.css` |

The floors are deliberate: an installed Android PWA can report
`env(safe-area-inset-bottom)` as `0` while drawing under its gesture bar, so the
floor keeps the composer above the bar; a larger reported inset wins.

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
  (12.5 / 12 / 13), usage provider names (13), the settings rail note comes from
  the same house mono on `.tver`/`.tname`; the phone's `.pwa-step` uses the same
  stack at 12.5px.
- Desktop scale in use (`apps/desktop/src/app.css`): 10px (theme miniature,
  status-panel tab count), 10.5px (context rail label, mode-pop caption,
  mode-fail code), 11px (tags, table headers, uppercase labels, attachment chips,
  session-mode button, `.ulimit-head`), 11.5px (mode note, usage window label and
  reset line, tool-card footer and "+N more", home chat age, `.copy-word`),
  12px (hints, secondary lines, footers, pills, key hints, theme-card name — the
  most used size), 12.2px (tool-card output), 12.5px (quiet pane lines, subtabs,
  provider names, dialog path and consequence lines, tool-card command, thinking
  row, About/General facts and fix hints), 13px (base UI text, menus, rows,
  notices, buttons, activity line, reasoning text, `.tool-card` body), 13.5px
  (`.voice-card h4`), 14px (body, header title under 900px, helper thread name),
  15px (dialog titles, pane headings, profile name), 16px (markdown h2, welcome
  h2, whats-new title),
  18px (markdown h1), `clamp(18px, 2.2vh + 10px, 24px)` (the home title), 20px
  (new-session title), 26px (welcome card h1).
- Phone scale in use (`apps/desktop/phone/src/phone.css`): 11px (badges,
  `.pwa-asked-title`), 11.5px (`.pwa-ask-k`, read-only badge), 12px (header
  context, card headers, time/meta, hints), 12.5px (band text, agent meta,
  `.pwa-said`), 13px (inbox subtitle, empty state, options, asked text), 13.5px
  (question message, workspace chips, floating pill), 14px (view switch, sheet
  paragraph, fullscreen editor body), 14.5px (refusal paragraph), 15px (phone
  base and ghost action), 16px (question, primary action), 17px (sheet and
  fullscreen titles), 18px (header title); 700 and 800 are used for emphasis
  (header title, card headers, badges, send/stop/primary actions).
- Weights: 600 for titles, section labels, filled actions and selected tabs;
  desktop uses 700 only on the selected status-panel count; phone adds 500/700/
  800 as listed; nothing else is heavier than body.
- Section labels are 11–12px uppercase with `letter-spacing: 0.05em`–`0.08em` in
  `--faint`, or 12px/600 in `--muted` with `letter-spacing: 0.02em` for sidebar
  group headers, pane headings and the tool card's tool name; `.ulimit-head`
  and `.agents th` use 11px/600 uppercase `0.05em` in `--faint`.
- Line heights outside the base: 1.2 (row sub-line), 1.3 (markdown headings),
  1.35–1.4 (menu items, mode-opt description, fullscreen title, usage window,
  tool-card miniature), 1.4 (hints, `.pwa-hint`, `.pwa-toast`-style lines, menu
  items), 1.45–1.5 (dialog consequence lines, About/General fix hints, phone
  threads and sheets), 1.55 (a dialog's consequence line, `.twhy`), 1.1
  (`.fnt-step-aa`), 1 (preview chip, context chip, whats-new version pill,
  tool-card kind chip, status count).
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
- Card padding: dialogs 18px (settings card 20px 24px), settings profile card
  12px 14px, tool card 8–10px, whats-new header 20px 24px 14px and notes 16px
  24px, welcome card 32px 36px, welcome choice 18px 20px, voice card 12px 14px.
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
- Status panel column (`.app.panelopen`): third grid column `320px`; with the
  sidebar collapsed/floating the grid is `minmax(0, 1fr) 320px`. The app window's
  minimum is 800×560 (`apps/desktop/src-tauri/tauri.conf.json`).
- Phone geometry (`apps/desktop/phone/src/phone.css`): every touch target is at
  least 44px tall (back button 44×44, view-switch options min-height 44px, send/
  stop 44×44, options/chips/field min-height 44px, history row 48px, primary
  action 48px); chat rows min-height 60px; header `padding: 8px 16px 12px`;
  card margins `12px 14px 0`; thread gap 14px and padding 16px; dock padding
  `10px 12px`; sheet padding `18px 18px calc(18px + var(--pwa-bottom))`.

## Radius

`apps/desktop/src/app.css`: 4px (inline code, user-bubble corner, tool-card
chevron, mode-fail code, `.twhy code`), 5px (a message's copy button, the tool
card's kind chip and duration chip), 6px (small chips, menu items in a popover,
tooltips, inline rename fields, skip link, attachment chips, `.home-quiet`,
`.home-restart-go`), 7px (a theme miniature, session-mode options and buttons),
8px (buttons, rows, inputs, icon buttons, rail tabs, subtabs, segmented controls,
font picker rows/lists, filter/options, voice-card buttons), 10px (cards,
notices, menus, popovers, tool card, `.new`, thumbnails, welcome found, welcome
choice, gate, session-mode popover, markdown `pre`, font preview, focused
outline targets), 12px (settings profile card, popover list, welcome choice,
font list, voice card, settings-pane subtabs rack), 14px (dialog cards, user
bubble), 16px (welcome card), 18px (composer), 22px (phone bottom sheet top),
999px (pills, tags, dots, thumbs, bars, send button, install bar, mic button,
context chips, status count, phone badges/chips/pill), 1–3px (context rails,
gauges, bars, phone stop square), 50% (activity dots, spinners, theme card dots,
theme swatches, phone send/stop/mic), `8px 8px 0 0` (folder tabs),
`14px 14px 4px 14px` (desktop user message).
`apps/desktop/phone/src/phone.css`: 3px (stop square, progress bars), 6px
(skeleton bars), 9px (view-switch option), 10px (back button, `.pwa-solo`),
12px (view switch, question options, field, asked prompt), 14px (fullscreen
editor, agent cards, history row, read-only block, primary action), 16px (inbox
card, notification offer), 18px (composer entry), 22px (stop sheet top), 999px
(pills, chips, badges, toast, grip), 50% (send/stop, live dot, idle ring, icon
circle, steps counter),
`16px 16px 4px 16px` (phone user bubble).

## Shadows and elevation

- `--shadow` (`0 8px 24px …` per theme) on `.dlg` (including the settings and
  whats-new cards), `.menu`, and the status-panel `.sp-tab-tip`.
- Fixed shadows, not the token: `.popover` `0 8px 24px rgba(0, 0, 0, 0.4)`,
  `.fnt-list` `0 8px 24px rgba(0, 0, 0, 0.4)`, `.mode-pop` `0 8px 24px rgba(0, 0,
  0, 0.35)`, the floating sidebar `8px 0 24px rgba(0, 0, 0, 0.45)`.
- Phone fixed shadows: `.pwa-pill` `0 6px 18px rgba(0, 0, 0, 0.45)`,
  `.pwa-ask` `0 -10px 24px rgba(0, 0, 0, 0.35)`, `.pwa-toast` `0 6px 18px rgba(0,
  0, 0, 0.5)`.
- Scrims: `.ovl` `rgba(0, 0, 0, 0.5)` at z-40 with the dialog card at z-41; the
  narrow-window sidebar's `.scrim` `rgba(0, 0, 0, 0.45)` at z-30 with the sidebar
  at z-40; phone `.pwa-scrim` `rgba(0, 0, 0, 0.5)`.
- Inset ring `inset 0 0 0 1px var(--border)` is the house hover outline for rows,
  rail tabs, menu items and icon buttons; the danger/warning/info notice edge is
  `inset 3px 0 0` in its tone, the model error box is a 1px danger border plus a
  3px inset danger edge, the voice warning card is a 1px
  `rgba(231, 180, 85, 0.55)` border plus a 3px inset `--warning` edge, and the
  phone "needs you" card is a 1px `color-mix(in srgb, var(--warning) 55%,
  transparent)` border plus a 3px inset `--warning` edge.
- Z order: status-panel tooltip 5, menus 15, icon tooltips 20, popovers /
  session-mode popover / font list / skip link / sidebar scrim 30, dialog scrim
  and floating sidebar 40, dialog card 41.

## Motion

- Transitions: 120ms ease on hover/selection for the settings rail entries,
  `.settings-pane .subtabs` tabs, `.settings-rail` and `.settings-pane .subtabs`
  background/color, theme cards, settings buttons, font-segment radios, the
  composer's session-mode chevron, `.think .chev` transform, `.settings-pane
  .alink` border-color, `.sp-tab-count` color/background, `.copy.copy-said`
  color, and `.row .ago` opacity; `.copy` opacity is 100ms ease.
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
  on phone skeleton bars, only under `prefers-reduced-motion: no-preference`).
- `@media (prefers-reduced-motion: reduce)` kills every transition and animation
  globally; the Working mark keeps its still glyph and its arc stops turning;
  the install bar becomes a still full-width bar at opacity 0.6; phone
  `.pwa-spin` stops; the phone skeleton never pulses because its animation is
  gated behind `no-preference`.

## Component rules

- **Shell** — `.app` is a grid of `280px minmax(0, 1fr)`; `.app.scollapsed` and
  `.app.soverlay` become one column, and `.soverlay .side` floats at
  `min(280px, 85vw)` over a `.scrim`; `.app.panelopen` adds the status panel's
  fixed `320px` third column (`minmax(0, 1fr) 320px` when the sidebar is
  collapsed/floating). `html, body`, `#app`, `.app` and `.main` use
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
  narrows to `min(var(--fresh-max), 100%)` (720px). `.chat-pane-body >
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
- **Working row** (`.work`): `.work` is a 6px-gap column; `.work-line` is one
  faint line (`padding: 0 4px`, 11.5px, gap 6px) with a 9px spinner and the
  elapsed seconds in tabular numbers (`.t` muted), and at its right the
  session-mode button (11px, radius 999, transparent 1px border, `padding: 1px
  7px`; `.hot` turns it `--danger` with a `currentColor` border; `.wait` turns
  it `--faint`; its `.dots` is a 9px `--muted` spinner). `.mode-pop` is a fixed
  292px card at radius 10px, `padding: 5px`, with a 10.5px faint `.cap` and
  `.mode-opt` rows on a `14px 1fr` grid (`padding: 6px 8px`, radius 7px); `.nm`
  12.5px/600, `.ds` 11px/1.35 muted in column 2, `.hot .nm` danger. `.mode-sep`
  is a 1px `--border` rule at `margin: 4px 6px`; `.mode-conf` is the same card
  (`padding: 8px 9px 9px`) asking one question with `.mode-btn` (12px, radius
  7px, `padding: 4px 11px`) and `.mode-btn.go` in danger; `.mode-fail` is one
  11px `--danger` line under the row (`padding: 0 4px`), its code at 10.5px on
  `--surface2`.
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
- **Notices**: `.notices` stacks with 8px gaps at `margin: 10px 20px 0`;
  `.notice` is `--surface2`, 1px `--border`, radius 10px,
  `padding: 8px 8px 8px 12px`, 13px, with `.err`/`.warn`/`.info` adding the 3px
  inset edge in `--danger`/`--warning`/`--accent`.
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
- **Composer dock**: `.composer-dock` is `width: min(var(--chat-max), calc(100% -
  48px))` centred with `margin: 0 auto 20px`. `.composer` is a column with 6px
  gap, 1px `--border`, radius 18px, `--surface`, `padding: 10px 12px 8px 16px`,
  and a 2px accent outline on `:focus-within`. Its textarea is transparent,
  `padding: 4px 0`, 24px minimum to 120px maximum, `line-height: 1.5`, `--faint`
  placeholder; a drag over it (`.over`) turns the border accent and the fill
  `--tint`.
  - The composer's ONE row under the input is `.row` and therefore collides with
    the sidebar row, so it resets height, padding, radius, background, shadow and
    cursor and keeps its own 12px layout. `.grp` groups keep a 6px rhythm with no
    group hover; `.vsep` is a 1px × 14px `--border` hairline; `.grow` is the
    flexible gap (`min-width: 6px`); `.folder` is the only 600 thing in the row
    (12px `--text`, ellipsized) and `.branch` sits beside it in 12px `--muted`
    with a 1.7 stroke glyph.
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
- **Context rail** (`.composer-dock .ctx-rail`, `design/composer-dock` S1/S5): a
  measure above the box, outside its border — `margin: 0 10px 10px`, a flex label
  row at `padding-bottom: 4px` in 10.5px `--faint` with tabular numbers (the
  percentage and a clock at the left, the window at the right) over a 2px
  `--border` track (radius 1px) whose accent fill keeps `min-width: 4px` and
  radius 1px. `.warning` turns the fill `--warning`, `.danger` `--danger`, so the
  number always carries the meaning too.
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
  `.thumb` is 72×72 with `object-fit: contain`, radius 10px, 1px `--border`,
  `--surface` fill; `.take` removes one at 16px radius 999 over
  `color-mix(in srgb, var(--bg) 78%, transparent)`, turning `--danger` on hover.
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
  only, so the five still marks never move. Reduced motion stops both. A helper
  thread's stop square (`.stop`, `apps/desktop/src/helpers/HelperThread.svelte`)
  is a 32px radius-8px button that sits in `--danger` and whose hover *is* the
  fill (`background: --danger`, glyph `--bg`, no ring); while its helper is not
  running it goes `--faint` and keeps its place, with no hover fill.
- **Menus** (`.menu`): `--surface`, 1px `--border`, radius 10px, `--shadow`,
  `padding: 6px 0`, `min-width: 210px`, `overflow: hidden`, `z-index: 15`
  (`.chat-menu` 190px; chat and workspace menus capped at
  `calc(280px - 24px)`); items are full-width, left-aligned, radius 0,
  `padding: 7px 12px`, 13px, line-height 1.4, nowrap; hover and
  `[data-highlighted]` fill `--tint`; a danger item (`.d`) takes `--danger` text
  only.
- **Dialogs** (`.dlg`): fixed centre, `width: min(440px, calc(100vw - 32px))`
  (settings `min(860px, calc(100vw - 48px))`, whats-new `min(560px,
  calc(100vw - 32px))`), `--surface`, 1px `--border`, radius 14px, `padding:
  18px`, `--shadow`, over the `.ovl` scrim (`rgba(0,0,0,0.5)`, z-40 / z-41).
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
  600, keyboard focus a 1px `--text` inset outline. (Language and Notifications
  use `.seg`; Shell home still uses the older `.home-choice`, `padding: 4px 10px`
  at 12px with a `--tint` pressed state inside a bordered 8px-radius
  `.home-choices` rack, plus `.home-restart`/`.home-restart-go` (12px accent
  outline button, radius 6px, `padding: 1px 8px`); not a `.seg`.)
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
- **Usage pane** (`.settings-pane .usecs`, `--ucols`): four equal-grid columns
  `96px minmax(0, 1fr) 46px 112px` at `gap: 0 12px`; each `.uprov` is a run
  (`padding: 18px 0`, 1px top border between providers, first padding-top 2px),
  `.uprov-head` a `minmax(0, 1fr) auto` baseline grid at `gap: 0 12px`,
  `.uname` 13px/600 monospace `--text` ellipsized, `.uplan` 12px `--faint`
  right-aligned; `.ulimit` margin-top 14px (10px when directly after a head),
  `.ulimit-head` 11px/600 uppercase `--faint` at 0.05em (turns `--warning` when
  `.reached`); `.uwindow` is that 4-column grid at `padding: 4px 0`, 12.5px
  `--text` at `line-height: 1.4`; `.ulabel` 11.5px monospace `--muted`
  ellipsized; `.ubar` is a 5px height, radius-3px `--border` track with a
  `min-width: 4px` fill in `--accent`, `--warning` or `--danger` by share;
  `.upercent` is 12px/600 monospace, right-aligned, tabular; `.ureset` is 11.5px
  `--faint` nowrap.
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
- **Status panel** (`status-panel` S1/S13): `.app.panelopen` adds the fixed
  `320px` third column; the chat keeps `minmax(0, 1fr)`. Tab counts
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
- **Welcome / first run**: `.welcome-card` is `min(820px, 100%)` on `--surface`
  with a 1px `--border`, radius 16px, `padding: 32px 36px`; h1 26px, h2 16px with
  a 10px glyph gap; `.welcome-found` is a radius-10px bordered strip
  (`padding: 12px 16px`); `.welcome-path`/`.welcome-where` are 12.5px monospace
  `--muted`; the two choices are a 2-column grid at 16px gaps (one column at
  ≤720px) of radius-12px cards (`padding: 18px 20px`, internal 10px gap) with
  the recommended one edged in `--accent`; `.welcome-badge` is an 11px accent
  pill in `--bg` text; `.welcome-go` is the accent-filled 10px-radius action
  (`padding: 10px 14px`, 600, hover `brightness(1.08)`) with a quiet transparent
  variant, 0.6 opacity when disabled. The install wait draws a 4px radius-999
  track that `--border` fills, with a 32 % accent bar travelling it for 1.6s,
  and its `.install-failed` box is a 1px `--danger` radius-10px card
  (`padding: 12px 16px`).
- **Focus**: `:focus-visible { outline: 2px solid var(--accent); outline-offset:
  2px }` globally; inside rails, subtabs, folder tabs, theme cards and the font
  picker a 1px accent outline at offset −1/−2px; segmented radios and `.fnt-seg`
  take a 1px `--text` inset outline at offset −2px; session-mode options/buttons
  and dialog controls keep the global 2px ring; the settings search field draws
  an accent border plus 1px accent inset outline on `:focus-within`.
- **Scrollbars**: 10px, transparent track, thumb in `--border` at radius 999 with
  a 2px transparent border, hover `--faint`; arrow buttons removed; webkit-only
  rules, so `scrollbar-width`/`scrollbar-color` are never set on desktop. Phone
  `.pwa-chips` hides its horizontal scrollbar (`scrollbar-width: none` plus
  `::-webkit-scrollbar { display: none }`) and uses touch scrolling; the phone
  thread and list never scroll sideways (`overflow-x: hidden`).
- **Accessibility**: color never carries meaning alone (numbers, words or icons
  repeat it); `[hidden]` is `display: none !important`; `.vh` and phone
  `.pwa-vh` are the screen-reader-only classes (`clip-path: inset(50%)`);
  `.settings-rail-note` and folded `.sp-tab-label` are clipped to a pixel
  instead of hidden; the skip link sits off-screen at `--accent`/`--bg` (radius
  6px, `padding: 6px 10px`) and lands at `left: 8px` on focus; `aria-disabled`
  (not `disabled`) is used where a reason line must stay reachable; every motion
  rule has a `prefers-reduced-motion` counterpart.

## Phone PWA geometry and component rules

Source: `apps/desktop/phone/src/phone.css` (read-only). All colours come from
`theme.css`'s `data-theme` blocks above; phone-only surfaces use
`color-mix()` of those tokens and fixed shadows.

- **Frame** — `html, body { height: 100%; margin: 0 }`, `body` at 15px/1.5
  `--bg`/`--text` with `overscroll-behavior: none`; `#app` is `100dvh`.
  `.pwa-app` is a flex column at `100dvh` with `padding-top: var(--pwa-top)`,
  `padding-bottom: var(--pwa-bottom)` and
  `padding-left/right: env(safe-area-inset-left/right, 0px)`. `.pwa-vh` is the
  clipped screen-reader class.
- **Header** (`.pwa-top`): flex, 10px gap, `padding: 8px 16px 12px`, 1px bottom
  border. `.pwa-back` is the 44×44 target (`margin-left: -10px`, radius 10px,
  transparent, `--accent`, hover `--surface2`, 22px stroke-2.2 glyph);
  `.pwa-hd` takes the rest; `.pwa-title` is 18px/700 ellipsized (`.small` 16px/
  600); `.pwa-ctx` is 12px `--faint` ellipsized at `margin: 1px 0 0`; `.pwa-live i`
  is a 7px `--success` dot.
- **Warning band** (`.pwa-band`): flex, 8px gap, `padding: 6px 16px`,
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
  11px/800).
- **Inbox** (`.pwa-list` / `.pwa-box`): `.pwa-list` is the screen's only vertical
  scroll box (`flex: 1`, `min-height/width: 0`, `overflow-y: auto`,
  `overflow-x: hidden`, touch scrolling). `.pwa-box` is `display: block` (never a
  row), `margin: 12px 14px 0`, `--surface`, 1px `--border`, radius 16px,
  `overflow: hidden`; `.need` adds a warning-mix border and `inset 3px 0 0
  var(--warning)` shadow. `.pwa-bh` is the 12px/700 uppercase `--faint` header
  (`letter-spacing: 0.06em`, `padding: 11px 14px 7px`, 8px gap; warning when
  `.need`); `.pwa-c` is its count badge (`min-width: 18px`, `height: 18px`,
  `padding: 0 5px`, radius 999, `--surface2`/`--muted`; `.need` turns it
  `--warning`/`--bg`). `.pwa-chat` rows are full-width buttons (`min-height:
  60px`, `padding: 12px 16px`, 12px gap, 1px bottom border
  `color-mix(in srgb, var(--border) 60%, transparent)`, last child none, active
  `--surface2`); `.pwa-mk` is 22×22; `.pwa-idle` is a 9px `--border` ring
  (1.5px); `.pwa-t` is 600 ellipsized; `.pwa-s` is 13px `--faint` ellipsized at
  `margin-top: 2px`; `.pwa-ago` is 12px `--faint`.
- **Thread** (`.pwa-thread-wrap` / `.pwa-scroll` / `.pwa-thread`): the wrapper is
  relative, flex, `min-width/height: 0`, `overflow: hidden`; `.pwa-scroll` is the
  thread's one scroll box (`overflow-y: auto`, `overflow-x: hidden`, relative,
  touch scrolling, `min-width: 0`); `.pwa-thread` is a 14px-gap column with
  16px padding. `.pwa-u` is a right-aligned user bubble (`max-width: 85%`,
  `padding: 9px 14px`, `--tint`, radius `16px 16px 4px 16px`, `line-height:
  1.45`); `.pwa-a` is plain text at `line-height: 1.55`. Reused `.tool-card`,
  `.think-row` and `.md` stay `min-width: 0; max-width: 100%`; on the phone the
  thread `.md` wraps `anywhere`, `.md pre` caps at 100%, and `.md table` is a
  block scroll box inside its own frame (cells keep `overflow-wrap: normal`).
  `.pwa-drop`/`.pwa-sub` are 12.5px `--faint` (`.pwa-sub` pads `12px 16px 0`);
  `.pwa-empty` is centered 13px `--muted` at `margin: 16px`, `padding: 28px 8px`.
  `.pwa-pill` is the floating 44px-high jump pill: absolute, centered 12px from
  the bottom, `padding: 0 18px`, radius 999, `--accent`/`--bg`, 13.5px/700,
  `box-shadow: 0 6px 18px rgba(0, 0, 0, 0.45)`.
- **Composer dock** (`.pwa-dock` / `.pwa-entry`): `.pwa-dock` is `flex: none`,
  `padding: 10px 12px 10px`, 1px top border, `--surface`. `.pwa-entry` is a flex
  row of draft and one action (`align-items: flex-end`, 8px gap, `min-width: 0`,
  `padding: 6px 6px 6px 14px`, 1px `--border`, radius 18px, `--bg`); focus-within
  turns the border `--accent`. `.pwa-ta` is `flex: 1; min-width: 0`, 32px
  min-height to 132px max-height, `padding: 6px 0`, transparent, 15px inherited,
  `line-height: 1.4`, `resize: none`, `overflow-y: hidden` (shown only when
  `.pwa-ta-full` overflows), faint placeholder, focus-visible outline none.
  `.pwa-sendb`/`.pwa-stopb` are 44×44 round targets (radius 50%):
  `.pwa-sendb` `--accent`/`--bg` (disabled opacity 0.4, 20px stroke-2.4 glyph);
  `.pwa-stopb` `color-mix(in srgb, var(--danger) 16%, transparent)` with a 12px
  radius-3px `--danger` square (disabled opacity 0.4). `.pwa-hint`/`.pwa-note`
  are 12px/1.4 `--faint` at `margin: 6px 4px 0`; `.pwa-note` is `--warning`.
- **Question zone** (`.pwa-ask`): `flex: none`, `padding: 12px 14px 14px`, 1px
  top border `color-mix(in srgb, var(--warning) 55%, transparent)`, `--surface`,
  `box-shadow: 0 -10px 24px rgba(0, 0, 0, 0.35)`. `.pwa-ask-k` is 11.5px/700
  uppercase `--warning` at 0.06em; `.pwa-ask-n` is its 6px-indented
  `--muted`/500 count; `.pwa-ask-q` is 16px/600 at `line-height: 1.4`;
  `.pwa-ask-m` is 13.5px/1.5 `--muted`. `.pwa-opts` stacks 8px gaps at
  `margin-top: 12px` (`.pwa-row` lays them in a row with equal `.pwa-opt`
  children); `.pwa-opt` is a 44px-min target (`padding: 0 14px`, 1px `--border`,
  radius 12px, `--surface2`, disabled opacity 0.6); `.pwa-pri` fills `--accent`
  with `--bg` text 700; `.pwa-dan` uses `color-mix` danger border 55% / fill 14%
  and `--danger` text 700; `.pwa-field` is full width, 44px min, `margin-top:
  12px`, `padding: 11px 14px`, 1px `--accent` border, radius 12px, `--bg`,
  `--text`.
- **Stop sheet** (`.pwa-scrim` / `.pwa-sheet`): a full-screen
  `rgba(0, 0, 0, 0.5)` scrim; the sheet is fixed to the bottom edge, a 10px-gap
  column, `padding: 18px 18px calc(18px + var(--pwa-bottom))`, 1px top border,
  radius `22px 22px 0 0`, `--surface`. `.pwa-grip` is 40×4 `--border` at radius
  999 (`margin: -6px auto 4px`); `.pwa-sheet-t` 17px, `.pwa-sheet-p` 14px/1.5
  `--muted`; `.pwa-sheet .pwa-opt` is full-width centered.
- **Fullscreen editor** (`.pwa-full`): fixed inset 0, 10px-gap column,
  `padding: calc(12px + var(--pwa-top)) 14px calc(14px + var(--pwa-bottom))`,
  `--bg`. `.pwa-full-t` is 17px/600 at `line-height: 1.35`; `.pwa-full-a` takes
  the rest (`padding: 12px 14px`, 1px `--border`, radius 14px, `--surface`,
  `--text`, `line-height: 1.5`, `resize: none`, focus border `--accent`).
- **Agents** (`.pwa-group` / `.pwa-card` / `.pwa-asked`): group labels are 12px/
  600 uppercase `--faint` at 0.05em (`margin: 14px 16px 4px`); `.pwa-card` is a
  full-width-minus-32px button at `margin: 10px 16px 0`, `padding: 12px 14px`,
  1px `--border`, radius 14px, `--surface2`, active border `--accent`;
  `.pwa-card-top` is an 8px-gap flex with `.pwa-mark`, a 600 ellipsized
  `.pwa-nm`, `.pwa-meta` (12.5px `--faint`, `margin-top: 4px`) and `.pwa-step`
  (monospace 12.5px `--muted`, `margin-top: 6px`). `.pwa-asked` is the prompt
  card (`padding: 10px 12px`, 1px border, radius 12px, `--surface`) with an
  11px/600 uppercase `--faint` title at 0.05em and 13px/1.45 `--muted` pre-wrap
  body.
- **Workspace chips** (`.pwa-chipwrap` / `.pwa-chips` / `.pwa-chip`): a
  header-bottom strip (`border-bottom: 1px --border`) with an 8px-gap, 16px
  horizontal-padding, horizontal-only scroller (`scrollbar-width: none`, webkit
  scrollbar hidden); chips are 44px-min pill buttons (`padding: 0 14px`, 1px
  `--border`, radius 999, `--surface`, 13.5px/600 `--muted`), pressed `--tint` +
  accent border/text. `.pwa-cl` ellipsizes at `max-width: 12em`; `.pwa-cd` is a
  7px `--warning` dot; `.pwa-fade` is a 22px right-edge gradient from transparent
  to `--bg`; `.pwa-ws` text is `--muted`.
- **History** (`.pwa-histrow` / `.pwa-hist` / `.pwa-foot`): the inbox's closing
  row is a 48px-min button (`width: calc(100% - 28px)`, `margin: 12px 14px 16px`,
  `padding: 0 14px`, 1px `--border`, radius 14px, `--surface`, `--text`, 10px
  gap, hover border `--accent`); `.pwa-hist` is a 1.8-stroke glyph; `.pwa-hn` is
  13px/600 `--faint` pushed right; `.pwa-chev` is an 18px `--faint` stroke-2
  chevron; `.pwa-foot` is 12px `--faint` on `padding: 10px 16px 12px` with a top
  border.
- **Read-only transcript** (`.pwa-badge` / `.pwa-plain`): the badge is an
  inline-flex 999px pill (`min-height: 26px`, `padding: 4px 10px`, 1px border,
  11.5px/600 `--faint`, 6px gap, `margin: 10px 16px 0`) with a 1.7-stroke eye
  glyph; `.pwa-plain` is a dashed 1px `--border` radius-14px `--surface` block
  at `margin: 16px`, `padding: 16px` (h2 15px/1.4, p 13.5px/1.5 `--muted`).
- **Loading skeleton** (`.pwa-skrow` / `.pwa-sk`): rows are 60px-min flex at
  `padding: 14px 16px`, 12px gap; bars are `--surface2` (11px high, radius 6px;
  `.pwa-g` 22×22 circle, `.pwa-t` 58% wide, `.pwa-m` 9px high at `margin-top:
  9px`, `.pwa-a` 26×9 pushed right). Bars pulse (`pwa-pulse 1400ms ease-in-out
  infinite`, 50% opacity 0.5) only under `prefers-reduced-motion: no-preference`.
- **Dormant composer / refusal** (`.pwa-dock.pwa-warn` / `.pwa-refuse` /
  `.pwa-act`): a warning dock's top border is `color-mix(in srgb, var(--warning)
  55%, transparent)`; `.pwa-dockrow` is an 8px-gap flex at `margin: 6px 2px 0`;
  `.pwa-solo` is a 44px-min quiet accent button (transparent, radius 10px,
  `padding: 0 8px`, 13px/600, disabled `--faint`); `.pwa-refuse` is a 10px-gap
  flex at `margin: 2px 2px 12px` with a 14.5px/1.45 sentence and a 20px
  `--warning`/`--bg` "!" circle (`.pwa-ic`, 13px/800). `.pwa-act` is the 48px-min
  full-width primary action (`padding: 0 14px`, 1px `--accent`, radius 14px,
  `--accent`/`--bg`, 16px/700, 9px gap); `.pwa-ghost` turns it into the quiet
  `--surface2`/`--text` 15px/600 variant; an entry box adjacent to an action
  takes `margin-top: 12px`. `.pwa-said` is the one-line live region (`padding:
  7px 16px`, 1px bottom border, `--tint`, 12.5px/1.4 `--text`); `.pwa-toast` is
  the floating 40px-min pill above the dock (`bottom: calc(104px +
  var(--pwa-bottom))`, centered, `padding: 10px 16px`, 1px `--border`, radius
  999, `--surface2`, 13px/600, `box-shadow: 0 6px 18px rgba(0, 0, 0, 0.5)`).
- **Notification offer** (`.pwa-offer` / `.pwa-steps` / `.pwa-tiny`): the push
  offer card has `margin: 12px 14px 0`, `padding: 14px`,
  `--surface`, 1px `--border`, radius 16px; `.on` changes the border to
  `color-mix(in srgb, var(--success) 40%, var(--border))`, `.warn` to
  `color-mix(in srgb, var(--warning) 45%, var(--border))`. `.pwa-offer-h` is a
  10px-gap flex with `align-items: flex-start` and its svg `flex: none;
  margin-top: 2px`; `.pwa-offer-t` is 15px/600; `.pwa-offer-p` is 13.5px/1.5
  `--muted` at `margin: 4px 0 0`; the card's `.pwa-act` takes `margin-top: 12px`;
  `.pwa-offer-err` is 12.5px/1.45 `--danger` at `margin: 8px 0 0`. `.pwa-steps`
  is a 6px-gap grid (`margin: 10px 0 0`, `padding: 0`, `list-style: none`,
  `counter-reset: pwa-step`); each `li` is a `22px 1fr` grid with 6px gap,
  13.5px/1.45 `--muted`, and its `li::before` is a 20×20 round counter
  (`counter-increment: pwa-step`, `content: counter(pwa-step)`, radius 50%,
  `--tint` fill, `--accent` text, 11px/700). `.pwa-tiny` is 12px/1.45 `--faint`
  at `margin: 10px 0 0`.
