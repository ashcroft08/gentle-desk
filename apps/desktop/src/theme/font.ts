// The page's typography: the reader's interface font and the base text size that
// Rust owns, painted on the page. Like the theme, the choice lives in the app
// config and survives a restart, and this module decides nothing: it copies the
// state onto the two elements the stylesheet reads, and keeps no copy of its own
// (a second copy could disagree with the config).
//
// Two elements, on purpose. `app.css` declares the window's typography ONCE, in
// the body's `font:` shorthand, so the family has to be restated on the body (the
// root's value alone never reaches it) and the size is the BODY's, which is what
// makes only what inherits from it scale: the explicit pixel sizes of the
// stylesheet - labels, metadata, the monospace stacks - stay exactly as drawn.
// Nothing here rewrites `app.css`, so the stylesheet still says which base the
// window is designed at (14px/1.5).
//
// The FIRST paint is why this is not a component: `main.ts` awaits `startFont()`
// beside `startTheme()` before it mounts the app, so a window opened with a stored
// family and size never draws the defaults first and reflows.
import { commands, events, type FontSizeView, type FontView } from '../contract/bindings'

/** The four families, in the order the picker draws them. */
export const FONTS: readonly FontView[] = ['system', 'arial', 'verdana', 'georgia']

/** The four steps of the base size, over the 14px the window draws today. */
export const FONT_SIZES: readonly FontSizeView[] = ['90', '100', '110', '125']

/**
 * The CSS family list each choice paints, spelled EXACTLY as the config's own
 * `css_stack()` (`crates/runtime/src/app_config/font.rs`) spells it: `system` is
 * today's list from `app.css`, and the other three are families Windows ships, so
 * no choice waits for a font someone would have to install.
 */
export const FONT_STACKS: Record<FontView, string> = {
  system: "-apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif",
  arial: "Arial, 'Helvetica Neue', Helvetica, sans-serif",
  verdana: 'Verdana, Geneva, Tahoma, sans-serif',
  georgia: "Georgia, 'Times New Roman', serif",
}

/** Each step's base size in pixels: 90% to 125% of the 14px base. */
export const FONT_SIZE_PX: Record<FontSizeView, string> = {
  '90': '12.6px',
  '100': '14px',
  '110': '15.4px',
  '125': '17.5px',
}

/** The typography of a window whose state has not been read yet. */
const DEFAULT_FONT: FontView = 'system'
const DEFAULT_FONT_SIZE: FontSizeView = '100'

/**
 * Puts `font` and `size` on the page: the family on the root and on the body,
 * the base size on the body, which is the element everything else inherits from.
 */
export function paintFont(font: FontView, size: FontSizeView): void {
  const stack = FONT_STACKS[font]
  document.documentElement.style.fontFamily = stack
  document.body.style.fontFamily = stack
  document.body.style.fontSize = FONT_SIZE_PX[size]
}

/**
 * Paints the typography of the state as it arrives: the one first read, which a
 * caller awaits before mounting anything, and then every push.
 *
 * A push that lands while the first read is in flight is NEWER than it, so the
 * read only paints when nothing has been pushed yet. A read or a listen that
 * fails leaves the defaults drawn, which is what a window with no config file
 * shows anyway.
 */
export async function startFont(): Promise<void> {
  let pushed = false
  try {
    await events.stateChanged.listen((event) => {
      pushed = true
      paintFont(event.payload.font, event.payload.font_size)
    })
  } catch {
    // Without the pushes the first read below still paints this frame's choice.
  }
  try {
    const view = await commands.getViewState()
    if (!pushed) paintFont(view.font, view.font_size)
  } catch {
    if (!pushed) paintFont(DEFAULT_FONT, DEFAULT_FONT_SIZE)
  }
}
