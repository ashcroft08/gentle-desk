# Phone PWA: a prepared draft with attached images must survive a reply snapshot

Maintainer-reported loss (0.12.x): a message typed with attached images in the
phone chat composer lost the images when the agent replied / the screen
re-rendered.

## Specs

- S1 (L1 verbatim): «tenia preparado un mensaje con imagenes y cuando me respondiste las imagenes desaparecieron» - a draft in a chat (text and attached images/documents, with their thumbnails) must stay in the composer while the same chat is open, across any snapshot-driven re-render or remount.
- S2 (L2, parent diagnosis): the chat composer's draft and attachment queue live in the `Dock` component instance (`composer/Dock.svelte` creates `createAttachments(...)` in init, keeps `draft` local, and `onDestroy` calls `attachments.dispose()` -> `clear()` which empties items and revokes the preview URLs). `Chat.svelte` unmounts the Dock when a pending dialog snapshot arrives (renders the AskZone instead) and `ChatBody` swaps to `ChatLoading` (with its own separate Dock) while `shell` drops `chat` on a chat move/rekey (`shell.svelte.ts move()/drop()`), so any such transition destroys the composer and its attachments. Fix: keep the draft (text + attachments with previews) for the chat across Dock remounts and loading flips, keyed by chat id; it is cleared only when the user sends successfully or removes items, or when the chat is no longer the same (never leak a draft into another chat). Previews must not be revoked while the draft is still held.
- S3 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

- T1 (S1, S2) worker: hold the chat composer draft + attachments per chat across Dock remounts (dialog snapshot, loading flip, rekey) with a reproduction test (mount Dock with attachments -> unmount/remount same chat -> attachments + draft + previews still there; other chat does not inherit; successful send clears). Commit: 084a409

## Log

- L1 (2026-12-16, maintainer, verbatim): «tenia preparado un mensaje con imagenes y cuando me respondiste las imagenes desaparecieron»
- L2 (2026-12-16, parent exploration): Dock.svelte:67 `createAttachments`, :74 `onDestroy(dispose)`, :77 local draft; queue.svelte.ts:159-169 dispose->clear revokes previews; Chat.svelte:116-132 Dock only in the `{:else}` of `detail.dialog !== null`; ChatBody swaps to ChatLoading (own Dock) when `chat === null` (shell drop on move/rekey); Chat.svelte:120 `{#key}` around AskZone. No existing test asserts draft/attachments survive a rerender/remount.
