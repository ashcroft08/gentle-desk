// The geometry of the two inline SVG primitives. Path data is copied verbatim
// from the Lucide icons the design artboard already uses
// (design/gentle-desk-v2/01a-tree-chat.html), so the drawing matches the design
// and the app adds no icon dependency and no external URL.
//
// Lucide is licensed under the ISC license: https://lucide.dev/license
//
// 0.2.0 (S3, D4): the NAME of each chat state is this app's own word, so the six
// of them are written in BOTH languages below - one English column (the one a bare
// `Mark` still draws) and a builder that answers the same record for a language.
// A row that asks for its names redraws them in the same tick the language is
// told (S2); the shapes and the colour tokens never change.

import type { LanguageView } from '../contract/bindings'

/** One drawn element: a path outline or a circle. */
export type Shape =
  | { kind: 'path'; d: string }
  | { kind: 'circle'; cx: number; cy: number; r: number }

const path = (d: string): Shape => ({ kind: 'path', d })
const circle = (cx: number, cy: number, r: number): Shape => ({ kind: 'circle', cx, cy, r })

/**
 * One element of an icon: the three shapes above plus a filled rectangle, which
 * the artboard draws for Stop (`<rect width="18" height="18" x="3" y="3"
 * rx="2">` inside `fill="currentColor"`). Marks never need it, so the filled
 * shape stays with the icons instead of widening what a chat mark may draw.
 */
export type IconShape = Shape | { kind: 'rect'; x: number; y: number; width: number; height: number; rx: number }

const rect = (x: number, y: number, width: number, height: number, rx: number): IconShape => ({
  kind: 'rect',
  x,
  y,
  width,
  height,
  rx,
})

/** The named icons the controls need: the sidebar's and the composer's. */
export type IconName =
  | 'plus'
  | 'search'
  | 'message-square'
  | 'folder'
  | 'folder-open'
  | 'folder-plus'
  // The sidebar header's collapse-all control: the stacked squares with a minus
  // the maintainer's mockup draws, for folding every workspace group at once.
  | 'collapse-all'
  | 'circle-plus'
  // The chat row's actions menu (T2), 01a's `i-more` symbol.
  | 'more'
  | 'send'
  | 'stop'
  | 'restart'
  | 'x'
  | 'back'
  | 'theme'
  // The footer's gear, which opens the Settings dialog (settings-dialog S5):
  // Lucide's `settings` icon, one outline around the hub.
  | 'settings'
  // The Settings dialog's rail (settings-dialog L4): Lucide's `house` for Shell
  // home and its `info` for About and updates, in the gear's own stroke.
  | 'house'
  | 'info'
  // The 0.1.12 rail's own two entries: Lucide's `users` for Profiles, whose
  // rows are the agents a profile routes, and its `key` for Account.
  | 'users'
  | 'key'
  // The 0.1.12 rail's Usage entry joined them: Lucide's `gauge`, the needle and
  // the dial's arc, for the one section about shares of a plan.
  | 'gauge'
  // The notifications pane's rail entry (notifications T4): Lucide's `bell`, the
  // dome and its clapper, exactly the shape the approved artboard draws.
  | 'bell'
  // The General rail entry (0.9.0 general S1): Lucide's `activity`, the one
  // polyline the approved artboard `08-general.html` draws first in the rail.
  | 'activity'
  // The model chip's two dropdowns (0.1.11): Lucide's `chevron-down`.
  | 'chevronDown'
  // The sidebar collapse toggle (responsive-sidebar S1): Lucide's `panel-left`
  // since 0.9.0 - the window with its side column, which says what the button
  // folds; the three lines of `menu` read as a menu, not as a panel.
  | 'panel-left'
  // The same toggle while the sidebar is OPEN (the maintainer, 0.9.0): the window
  // with its side column painted, so the icon shows the state the click will undo.
  | 'panel-left-filled'
  // The composer dock's three (design/composer-dock): Lucide's `clock` for the
  // context rail, the approved artboard's four-point spark for the model select
  // and its ascending bars for the effort select.
  | 'clock'
  | 'model'
  | 'effort'
  // The status panel's own five (status-panel S1, S2): the artboard's sheet for
  // Cambios, its checked lines for Tareas, its spoked hub for Trabajos, a shield
  // for Revisión, and the check a finished agent wears (the ring beside it is
  // CSS, not a path).
  | 'file'
  | 'list-checks'
  | 'cog'
  | 'shield'
  | 'check'
  // The status panel's toggle (status-panel S3): `panel-left`'s mirror, so the
  // chat header says the same thing about the right column that the sidebar
  // toggle says about the left one.
  | 'panel-right'
  | 'panel-right-filled'
  // The chat header's Perfil button (status-panel S11): Lucide's `user`, the one
  // person glyph the approved `02-header-icons.html` draws. It replaces the
  // tablist's third tab, so "profile" reads as a person, not as a word.
  | 'user'
  // The Settings rail's Celular entry (phone-access T1b, S2): Lucide's
  // `smartphone`, the handset the section is about, so the rail says "phone"
  // with the drawing the word means.
  | 'smartphone'
  // The sidebar footer's Engram button (engram-view, S1): Lucide's `brain`.
  | 'brain'
  // The Engram viewer's delete actions: Lucide's `trash-2`.
  | 'trash'
  // The composer's minimalist marks (composer-queued-redesign): Lucide's `zap`
  // and `flame` for the two danger modes, `image` for an image marker token,
  // and `pencil` for editing a queued prompt.
  | 'zap'
  | 'flame'
  | 'image'
  | 'pencil'
  | 'pie'
  // The right rail's icons (shell-rail-pickers-modal T5): files, git branch
  // and the arrow panel toggle; plus the sidebar's arrow.
  | 'files'
  | 'git-branch'
  | 'panel-arrow'
  | 'panel-right-arrow' | 'terminal'
  // The status popover's review-mode chip (rdd-status S2): Lucide's `eye` when
  // RDD is on or unknown, and its crossed `eyeOff` when it is off.
  | 'eye' | 'eyeOff'

const FOLDER = 'M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z'
const FOLDER_OPEN =
  'm6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2'

export const ICON_SHAPES: Record<IconName, IconShape[]> = {
  plus: [path('M5 12h14'), path('M12 5v14')],
  search: [path('m21 21-4.34-4.34'), circle(11, 11, 8)],
  'message-square': [path('M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z')],
  folder: [path(FOLDER)],
  // The header row's two states: closed and open folder, no chevron (D6).
  'folder-open': [path(FOLDER_OPEN)],
  'folder-plus': [path('M12 10v6'), path('M9 13h6'), path(FOLDER)],
  'collapse-all': [path('M8 4h11a2 2 0 0 1 2 2v9'), path('M6 8h12a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2Z'), path('M9 14.5h6')],
  'circle-plus': [circle(12, 12, 10), path('M8 12h8'), path('M12 8v8')],
  // Lucide's `trash-2`: the lid, the bin and its two lines.
  trash: [path('M3 6h18'), path('M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6'), path('M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2'), path('M10 11v6'), path('M14 11v6')],
  // The row's "..." menu (T2): the artboard's `i-more` symbol, three dots.
  more: [circle(12, 12, 1), circle(19, 12, 1), circle(5, 12, 1)],
  // The composer's two actions and the restart notice's: the artboard's own
  // paths (01a, the `i-send`, `i-stop`, `i-restart` and `i-x` symbols).
  send: [path('m5 12 7-7 7 7'), path('M12 19V5')],
  stop: [rect(3, 3, 18, 18, 2)],
  restart: [path('M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8'), path('M3 3v5h5')],
  x: [path('M18 6 6 18'), path('m6 6 12 12')],
  // The model chip's two dropdowns (0.1.11): Lucide's `chevron-down`.
  chevronDown: [path('m6 9 6 6 6-6')],
  // The sidebar collapse toggle (responsive-sidebar S1): Lucide's `panel-left`,
  // the rounded window as one outline path (the `rect` kind is the FILLED one) and
  // the line that marks the column.
  'panel-left': [path('M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z'), path('M9 3v18')],
  // The open state: the same outline and divider, with the column itself painted
  // (the `rect` kind is the filled one, as Stop's square is).
  'panel-left-filled': [path('M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z'), path('M9 3v18'), rect(3, 3, 6, 18, 2)],
  // The helper thread's Back, 01b's `i-back` symbol.
  back: [path('m12 19-7-7 7-7'), path('M19 12H5')],
  // The footer theme control, 01a's `i-theme` symbol: a half-filled circle.
  theme: [circle(12, 12, 10), path('M12 18a6 6 0 0 0 0-12v12z')],
  // The footer's gear button: Lucide's `settings` icon, the toothed outline and
  // its hub, drawn in the same two-shape style as the theme control above.
  settings: [
    path('M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z'),
    circle(12, 12, 3),
  ],
  // The rail's Shell home entry: Lucide's `house`, the door and the roof wall.
  house: [
    path('M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8'),
    path('M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z'),
  ],
  // The rail's About entry: Lucide's `info`, the ring, the stem and the dot. The
  // same three-shape style as the two above.
  info: [circle(12, 12, 10), path('M12 16v-4'), path('M12 8h.01')],
  // The rail's Profiles entry (0.1.12): Lucide's `users`, two heads on one line.
  users: [
    path('M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2'),
    circle(9, 7, 4),
    path('M22 21v-2a4 4 0 0 0-3-3.87'),
    path('M16 3.13a4 4 0 0 1 0 7.75'),
  ],
  // The rail's Account entry (0.1.12): Lucide's `key`, the ring and the bit.
  key: [
    circle(7.5, 15.5, 5.5),
    path('m21 2-9.6 9.6'),
    path('m15.5 7.5 3 3L22 7l-3-3'),
  ],
  // The rail's Usage entry (0.1.12): Lucide's `gauge`, the needle and the arc.
  gauge: [path('m12 14 4-4'), path('M3.34 19a10 10 0 1 1 17.32 0')],
  // The rail's Notifications entry (notifications T4): Lucide's `bell`, the dome
  // and the clapper, the two paths the approved artboard draws.
  bell: [
    path('M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326'),
    path('M10.268 21a2 2 0 0 0 3.464 0'),
  ],
  // The rail's General entry (0.9.0 general S1): Lucide's `activity`, the heartbeat
  // line the approved artboard draws - one path, no circle.
  activity: [path('M22 12h-4l-3 9L9 3l-3 9H2')],
  // The context rail's clock (design/composer-dock): Lucide's `clock`, the ring
  // and its two hands.
  clock: [circle(12, 12, 9), path('M12 7.5V12l3 2')],
  // The model select's mark: the approved artboard's four-point spark, the one
  // path it draws in the accent colour.
  model: [path('M12 3l2.1 6.9L21 12l-6.9 2.1L12 21l-2.1-6.9L3 12l6.9-2.1z')],
  // The effort select's mark: the artboard's three ascending bars.
  effort: [path('M4 19h3v-5H4zM10.5 19h3V9h-3zM17 19h3V5h-3z')],
  // The status panel's Cambios tab: Lucide's `file`, the sheet and its fold.
  file: [path('M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z'), path('M14 2v4a2 2 0 0 0 2 2h4')],
  // Its Tareas tab: Lucide's `list-checks`, two ticked lines and three plain ones.
  'list-checks': [path('m3 17 2 2 4-4'), path('m3 7 2 2 4-4'), path('M13 6h8'), path('M13 12h8'), path('M13 18h8')],
  // Its Trabajos tab: the artboard's spoked hub, scaled from its 16 grid to the
  // house's 24 grid (every coordinate times 1.5).
  cog: [path('M4.5 9.75 7.5 6.75'), path('M16.5 17.25 19.5 14.25'), path('M1.5 12h3'), path('M19.5 12h3'), path('M12 1.5v3'), path('M12 19.5v3'), circle(12, 12, 3.75)],
  // (The composer's zap, flame, image and pencil sit at the end of the table.)
  // Its Revisión tab: Lucide's `shield`, the one outline the artboard draws.
  shield: [path('M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z')],
  // The check a finished agent's card wears: Lucide's `check`.
  check: [path('M20 6 9 17l-5-5')],
  // Lucide's `eye`: the open eye with its pupil ring (rdd-status S2).
  eye: [path('M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0'), circle(12, 12, 3)],
  // Lucide's `eyeOff`: the same eye crossed out, for RDD off (rdd-status S2).
  eyeOff: [path('M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49'), path('M14.084 14.158a3 3 0 0 1-4.242-4.242'), path('M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143'), path('m2 2 20 20')],
  // The composer's minimalist marks: Lucide's `zap`, `flame`, `image`, `pencil`.
  zap: [path('M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z')],
  flame: [path('M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z')],
  image: [rect(3, 3, 18, 18, 2), circle(9, 9, 2), path('m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21')],
  pencil: [path('M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z'), path('m15 5 4 4')],
  // Lucide's `chart-pie`: the context window's own mark (gauge stays Usage's).
  pie: [path('M21 12c.552 0 1.005-.449.95-.999a9 9 0 0 0-8.951-8.951C12.449 3.005 12 3.448 12 4v7a1 1 0 0 0 1 1z'), path('M21.21 15.89A10 10 0 1 1 8 2.83')],
  files: [path('M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z'), path('M4 16c-1.1 0-2-.9-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2')],
  'git-branch': [path('M6 3v12'), circle(18, 6, 3), circle(6, 18, 3), path('M18 9a9 9 0 0 1-9 9')], terminal: [path('m4 17 6-6-6-6'), path('M12 19h8')],
  'panel-arrow': [path('M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z'), path('M9 3v18'), path('m16 15-3-3 3-3')],
  // The right rail's mirror toggle: the right column and an arrow pointing right
  // when the panel is open (hiding toward its edge); rotation points it left when closed.
  'panel-right-arrow': [path('M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z'), path('M15 3v18'), path('m8 15 3-3-3-3')],
  // The status panel's toggle (S3): `panel-left` mirrored, the window and its
  // RIGHT column, outlined while the panel is closed and painted while it is open.
  'panel-right': [path('M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z'), path('M15 3v18')],
  'panel-right-filled': [path('M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z'), path('M15 3v18'), rect(15, 3, 6, 18, 2)],
  // The header's Perfil button (status-panel S11): Lucide's `user` verbatim - the
  // head's circle and the shoulders' arc, outline only.
  user: [circle(12, 7, 4), path('M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2')],
  // The rail's Celular entry (phone-access T1b): Lucide's `smartphone` verbatim -
  // the handset's rounded body with its screen's rounded edge and the home
  // button's line.
  smartphone: [
    path('M12 18h.01'),
    path('M17 2H7a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2z'),
  ],
  // The footer's Engram button (engram-view, S1): Lucide's `brain` verbatim -
  // both lobes and the inner fold, outline only.
  brain: [
    path('M12 18V5'),
    path('M15 13a4.17 4.17 0 0 1-3-4 4.17 4.17 0 0 1-3 4'),
    path('M17.707 6.294A3 3 0 1 0 12 5a3 3 0 1 0-5.707 1.294'),
    path('M17.996 5.125a4 4 0 0 1 2.526 5.77'),
    path('M18 18a4 4 0 0 0 2-7.465'),
    path('M19.967 17.482a4 4 0 1 1-7.967.517 4 4 0 1 1-7.967-.517'),
    path('M6 18a4 4 0 0 1-2-7.465'),
    path('M6.004 5.125a4 4 0 0 0-2.526 5.77'),
  ],
}

/** The six chat states a session row can mark, as the contract names them. */
export type MarkKind = 'Working' | 'Queued' | 'Opening' | 'NewReply' | 'NeedsAttention' | 'Ended'

export const MARK_SHAPES: Record<MarkKind, Shape[]> = {
  Working: [path('M21 12a9 9 0 1 1-6.219-8.56')],
  Queued: [circle(12, 12, 10), path('M12 6v6l4 2')],
  Opening: [
    path('M12 2v4'),
    path('m16.2 7.8 2.9-2.9'),
    path('M18 12h4'),
    path('m16.2 16.2 2.9 2.9'),
    path('M12 18v4'),
    path('m4.9 19.1 2.9-2.9'),
    path('M2 12h4'),
    path('m4.9 4.9 2.9 2.9'),
  ],
  NewReply: [
    path('M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719'),
  ],
  NeedsAttention: [
    path('m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3'),
    path('M12 9v4'),
    path('M12 17h.01'),
  ],
  Ended: [circle(12, 12, 10), path('m15 9-6 6'), path('m9 9 6 6')],
}

/** The English name of each mark: the `aria-label`, never a bare colour. */
export const MARK_LABELS: Record<MarkKind, string> = {
  Working: 'Working',
  Queued: 'Queued',
  Opening: 'Opening',
  NewReply: 'New reply',
  NeedsAttention: 'Needs attention',
  Ended: 'Ended',
}

/**
 * Neutral Spanish: no voseo, no regionalisms, nothing left in English. Every one
 * of the six is a word of ours, so every one of them changes.
 */
const MARK_LABELS_ES: typeof MARK_LABELS = {
  Working: 'Trabajando',
  Queued: 'En cola',
  Opening: 'Abriendo',
  NewReply: 'Respuesta nueva',
  NeedsAttention: 'Necesita atención',
  Ended: 'Terminado',
}

/**
 * The six mark names in `language`, the whole record at once (D4). `MARK_LABELS`
 * stays the English column because it is also the default name a bare `Mark`
 * draws; a caller that knows the language asks here instead.
 */
export function markLabelsCopy(language: LanguageView): typeof MARK_LABELS {
  return language === 'es' ? MARK_LABELS_ES : MARK_LABELS
}

/** The one design-system token each mark takes its colour from. */
export const MARK_VARS: Record<MarkKind, string> = {
  Working: '--accent',
  Queued: '--muted',
  Opening: '--muted',
  NewReply: '--success',
  NeedsAttention: '--warning',
  Ended: '--danger',
}
