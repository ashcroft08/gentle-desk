# Modal Uso and Perfil, lateral drawer for Agentes (chat never replaced)

Branch: `feat/views-modals` (from `main` after release 0.13.1). Desktop app (`apps/desktop`); phone PWA tabs stay unchanged.

## Specs

- **S1 (verbatim):** "una cosa de diseño, ahora lo que es uso, perfil y lo de los agentes ocupa la vista del chat, que piensas sobre usar modales para visualiar?"
- **S2 (verbatim):** "ya dale con tu recomendacion luego de que acabe lo de la pwa"
  Recommendation accepted: the chat is no longer replaced by a `view`. **Uso** opens in a modal dialog (wide, scrollable, dialog semantics/aria-modal, close with Escape or its close control, header gauge button toggles it with the pressed/expanded state). **Perfil** opens in a modal dialog (same treatment; the chat stays mounted behind; ProfilePanel's own nested dialogs must keep working or be verified). **Agentes** (the helper/agent thread) opens in a lateral drawer/panel on the side so the chat stays visible and usable while reading the live agent thread, with its own scroll and a close control that returns focus. Focus returns to the control that opened each surface; an open modal owns Escape; the chat's draft/thread state is never lost.

## Tasks

- T1 — S1, S2 — Replace the `view` main-view swap in App.svelte with: Uso modal, Perfil modal, Agentes lateral drawer; header/panel card toggles updated; styles for modal/drawer; tests — route: worker — commit: 04fbde1

## Log

- L1 (verbatim design question):
  una cosa de diseño, ahora lo que es uso, perfil y lo de los agentes ocupa la vista del chat, que piensas sobre usar modales para visualiar?
- L2 (verbatim approval):
  ya dale con tu recomendacion luego de que acabe lo de la pwa
- L3 (evidence map): `apps/desktop/src/App.svelte:73` `let view = $state<'chat' | 'profile' | 'usage'>('chat')`, derived `profileShown`/`usageShown`/`chatShown` (lines ~87-93), `ChatHeader` receives `profileOpen`/`usageOpen` and toggles (lines ~248-255), views stack renders chat (`ChatPane`), profile (`ProfilePanel`), usage (`UsageView`), and `HelperThread` when `openThread !== null` (lines ~256-285). `Header.svelte`/`HeaderViewToggles.svelte` hold the Uso and Perfil icon buttons with Escape closing the active view and focus refs. `StatePanel.svelte` opens helpers via `onShowAgent` -> `openThread`. Dialogs are bits-ui `Dialog` (`src/dialogs/Dialogs.svelte`, `WhatsNewDialog.svelte`, `SettingsDialog.svelte`), styles `.ovl`/`.dlg`/`.dlg.wide` in `app.css` (max-height + overflow-y + overscroll-behavior; wide 760px). Existing tests: `App.tabs.test.ts` (profile/usage open/close/Escape/chat draft preservation), `chat/Header.test.ts` (button order/aria/Escape/focus), `settings/UsageView.test.ts`, profile/helper tests, `panel/StatePanel.test.ts`.
