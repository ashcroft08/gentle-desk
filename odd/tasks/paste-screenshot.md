# Paste a screenshot into the chat

Pasting a screenshot from the clipboard (Ctrl+V in the composer) attaches it to
the draft without saving a file first, exactly like the reference app: a chip
in the composer and the image rendered in the sent message.

## Specs

- S1 (L1 verbatim): «cuando capturo puedo pegar en el chat de una sin tener que
  guardar la imagen y se muestra en el chat con un texto asi» — pasting an
  image from the clipboard attaches it immediately, no temp file dance for the
  user, and it appears in the composer and then in the sent message like an
  image attached with the clip.
- S2: reuse what exists — the chip row (`composer/Attachments.svelte`), the
  draft (`attachment-draft.ts`), the wire shape (`prompt.images` base64,
  `rpc/codec.rs:11-21`), and the sent-message render
  (`thread/UserMessage.svelte` + `gentle-image` scheme). What is missing: a
  clipboard image read (`apps/desktop/src-tauri/src/clipboard.rs` uses arboard
  with the image feature deliberately off, Cargo.toml:31-36), a bytes →
  `Attachment` entry point (`Images::attach` only takes paths and reads from
  disk, `images.rs:139-180`), and a paste listener on the composer textarea
  (`Composer.svelte` has none).
- S3: text paste keeps working unchanged; a clipboard without an image pastes
  text as today (the image path only fires when the clipboard holds a bitmap);
  existing caps (`MAX_IMAGES`/`MAX_TOTAL`, images.rs:29-33) still apply.
- S4: nothing else changes — no new UI beyond the existing chip, no settings.

- S5 (L-browser verbatim): «copio una imagen de donde sea por ejemplo del navegador y no la puedo pegar en la app en cambio aqui en la terminal si con alt+v. podemos hacer que la app se pueda pegar» - an image copied from a browser ("Copiar imagen") pastes into the composer exactly like a screenshot. Evidence 2026-12-15: after Chrome "Copiar imagen" the clipboard holds PNG, Format17 (CF_DIBV5), HTML Format, UniformResourceLocatorW, Chromium internal formats, Bitmap and DeviceIndependentBitmap (CF_DIB); ContainsImage=True.

## Tasks

- T2 (S1-S4) Route: gentle-ai-worker, one commit on
  `feat/paste-screenshot` (branch from `main`). Enable arboard's `image-data`
  feature, add `read_image` to `clipboard.rs`, a bytes-taking attach path
  (write-through `Images` + preview like the path-based one), and an
  `onpaste` handler on the composer that asks the backend for the clipboard
  image and calls the existing draft attach. Test-first: RED before the fix
  (a paste test asserting the draft gains an image and the wire prompt carries
  it), GREEN after, PRESERVE the text-paste and clip/drop paths verbatim.
  Report each check as `<command>: <observed result>`: focused tests first,
  then `cd apps/desktop && npx eslint src && npm run check`, full
  `npx vitest run`, `CARGO_BUILD_JOBS=2 cargo test -j 2 -p gentle-desk-app`,
  `cargo fmt --all --check`, `cargo clippy -j 2 --workspace --all-targets --
  -D warnings`. Do not commit.

- T3 (S5) Route: gentle-ai-worker. Diagnose why a browser-copied image does not attach (suspects: the composer's paste handler treats the clipboard as a TEXT paste because HTML Format/URL are present, so the native image read never runs; or the CF_DIB/V5 parser refuses Chrome's 32-bit bitmap) and fix it so the image attaches; text paste with no image stays unchanged. Commit: -

## Allowed edit surfaces

- apps/desktop/src/composer
- apps/desktop/src/test-support
- apps/desktop/src-tauri/src (clipboard.rs, images.rs, commands.rs, bridge/images.rs)
- apps/desktop/src-tauri/Cargo.toml
- apps/desktop/src-tauri/capabilities
- apps/desktop/src-tauri/tests

Risk: item 5 — enabling `arboard/image-data` pulls new image-decoding
dependencies into the desktop build. Tests plus one independent verifier.

## Log

- L1 (2026-12-13, verbatim): «otra cosa es gentle desktop gpui cuando capturo
  puedo pegar en el chat de una sin tener que guardar la imagen y se muestra en
  el chat con un texto asi, podemos hacer eso en la app?».
- L2 (2026-12-13, explore): attachments work via paths (pick_files, describe,
  Images::attach reads from disk, base64 on the wire); sent messages already
  render images via the gentle-image scheme; clipboard is copy-only text
  (arboard, image feature off); no paste handler exists.
- L3 (2026-12-13): maintainer approved doing both improvements, then release
  0.9.3.
- L4 (2026-12-13): the maintainer approved the feature; the parent routed the implementation to the no-new-package
  design (option 3 of the worker's surface question): reading CF_DIB via clipboard-win + PNG via png, both already
  in Cargo.lock, keeps the -j 2 build and CI lean against ~60 new image-decoding packages. Cargo.lock gains only
  the direct-dependency lines, authorized as a write surface for this task.
- L5 (2026-12-13): T2 DELIVERED, S1-S4, all green (clipboard_paste 22, desk-app 860, vitest 220 files/1794 tests,
  eslint 0, svelte-check 0, fmt/clippy clean; RED observed both sides incl. the owed composer RED). Cargo.lock:
  two dependency-list lines, no new packages. Known limits: a live-clipboard pass does not prove a real capture
  (it skips when no bitmap is held); a blocked clipboard logs one stderr line and attaches nothing; RGBA above the
  512 MB parser guard is refused silently.
- L-browser (2026-12-15, maintainer, verbatim): «podriamos arreglar algo, copio una imagen de donde sea por ejemplo del navegador y no la puedo pegar en la app en cambio aqui en la terminal si con alt+v. podemos hacer que la app se pueda pegar». Clipboard formats after Chrome "Copiar imagen" recorded in S5. T3 opened.
- T3 DELIVERED (2026-12-15): S5, browser-copied images paste. The composer takes an image+HTML/URL
  paste (preventing the default HTML/text paste) while text-only stays the box's own; the clipboard
  reader prefers Chrome's registered PNG format (validated) and falls back to CF_DIB (the captured
  Chrome CF_DIB also decoded). Composer 237 tests, clipboard_paste 32; eslint 0, svelte-check 0,
  fmt/clippy clean; RED observed both sides.
