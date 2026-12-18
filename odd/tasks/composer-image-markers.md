# Composer image references: [img#N] markers in the draft text

Branch: `feat/0.15.1-polish` (from `origin/main` 7c99e4d, 0.15.0). Desktop web only (phone untouched).

## Specs

- **S1 (verbatim):** "otra cosa si ves como al escribir en la parte que pego se hace referencia a la imagen asi quiero en la app que diga [img#1] o entre parentesis lo que se vea mejor" — the reference screenshot is the pi TUI: attached images listed above ("[Image#1] png · 992×867 · 48 KB", "[Image#2] …", "[Image#3] …") and the prompt text carries `[Image#1]`, `[Image#2]`, `[Image#3]` inline where they were attached.
  Chosen format: `[img#N]` (shorter, same idea). When an image is pasted or attached to the composer of a chat, a `[img#N]` marker is inserted into the draft text at the caret position (replacing the selected text when there is a selection; appended at the end when the textarea has no focus/caret), where N is the 1-based position of that image among the chat's pending images (attach order, same as the thumbnails). Multiple images in one paste/drop get consecutive markers. The marker is only added when the backend actually accepted the image (no marker for refused/over-cap attaches). Removing an image removes its `[img#N]` marker and renumbers the later markers (`[img#k]` with k>N becomes k-1). The text with markers is sent as typed (the RPC still carries the images; the thread shows the literal marker next to the thumbnails). Renumerating/removing only touches exact `[img#N]` tokens.

## Tasks

- T1 — S1 — Pure marker helpers (insert at caret/replace selection, remove + renumber) with unit tests; wire Composer paste/drop (marker inserted when the chat's `images` prop grows with new ids, using the caret captured at paste/drop time) and image removal (`take(id)` path removes + renumbers); update Composer tests (paste, images, attachments, rekey), keep thread rendering plain text — route: worker — commit:

## Log

- L1 (verbatim): "otra cosa si ves como al escribir en la parte que pego se hace referencia a la imagen asi quiero en la app que diga [img#1] o entre parentesis lo que se vea mejor" + attached image of the pi TUI.
- L2 (explore mxsjhlv9-3-vmt9 evidence): paste `Composer.svelte:197-201` (`clipboardHasImage` composer/paste.ts:10-19) -> `pasteImage` -> Rust `images::attach_bytes`; drop -> `attach(paths)` -> `attachImages` (attachment-draft.ts:47); pending images per chat Rust `Images.pending` (images.rs:222-231) exposed as `chat.images` (state_view.rs:295-303, ImageView {id,name,preview_url}); thumbnails `ImageShots.svelte:22-39` with remove -> `take(id)` Composer.svelte:230-232 -> `removeImage`; draft text per chat `draft-state.svelte.ts:29-58` (`text`, `setText`, `rekey`), textarea `box` in Composer.svelte:65,256-261; insert-at-caret pattern `composer/voice.ts:141-149`; `send()` Composer.svelte:216-227 sends `promptWithPaths(text, attached paths)` verbatim; thread user text rendered plain escaped in `UserMessage.svelte:14-23` (thumbnails above, text literal); RPC gets `Attached image:` lines appended server-side (images.rs:742-758, prompt_text 793-802) — untouched; tests composer/Composer.paste.test.ts, Composer.images.test.ts, Composer.attachments.test.ts, Composer.rekey.test.ts, attach.test.ts, drop.test.ts, thread/UserMessage.test.ts.
