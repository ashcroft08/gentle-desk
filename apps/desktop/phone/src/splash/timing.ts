// The in-app splash's two beats (phone-splash S3b): it stays while the rose and
// wordmark arrive, then fades out and removes itself. The whole sequence stays
// under two seconds and never holds the app back: the app mounts underneath at
// once.
//
// The wordmark types one column at a time from `cellsOf(MASK)`; the splash's
// CSS scales that stagger by SPLASH_TYPE_SCALE and ends each cell after
// SPLASH_TYPE_MS, so the last letter settles well before SPLASH_HOLD_MS (T1 S2:
// the fade must never start with the right half of the wordmark still typing).
export const SPLASH_HOLD_MS = 1700
export const SPLASH_FADE_MS = 250
export const SPLASH_TYPE_SCALE = 0.55
export const SPLASH_TYPE_MS = 270
