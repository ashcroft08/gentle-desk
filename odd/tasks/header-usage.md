# Header Usage view: move Uso from Settings to the chat header

Branch: `feat/header-usage` (from `main`). Desktop app only (`apps/desktop`).

## Specs

- **S1 (verbatim):** "otra cosa podemos pasar eso de Uso que esta en ajustes a lado de perfil en el header para que sea mas rapido ver mi cuota"
  The Usage (Uso) view moves out of Settings to an icon button in the chat header next to the Profile button. Opening it shows the same usage pane (providers, plan, quota windows, "Check again", install-in-terminal states) in the main view so the quota is one click away; the chat stays mounted behind it and Escape returns to the chat with focus on the button, like Profile. The usage read runs when the view is opened (same `settings_snapshot` read through `createSettingsRead`). Uso leaves the Settings rail, its pane branch, copy and search; existing Settings behavior stays intact.

## Tasks

- T1 — S1 — Header Usage button + UsageView wired in App; Uso removed from Settings (sections, copy, pane, Sidebar prop) with EN/ES copy and tests — route: worker — commit: this commit

## Log

- L1 (verbatim user request):
  otra cosa podemos pasar eso de Uso que esta en ajustes a lado de perfil en el header para que sea mas rapido ver mi cuota
- L2 (evidence map): Usage view is `apps/desktop/src/settings/UsagePane.svelte` (props `usage`, `refreshing`, `onRefresh`), rendered by `settings/SettingsDialog.svelte` branch `selected === 'usage'` using `createSettingsRead()` from `settings/snapshot.svelte.ts` (`settingsSnapshot()` via `bridge.ts`). Rail entry lives in `settings/sections.ts` (`'usage'`, icon `gauge`, keywords) and words in `settings/copy.ts` titles/hints (EN `usage: 'Usage'`, ES `usage: 'Uso'`). Header is `apps/desktop/src/chat/Header.svelte`: right edge order is `.sp`, Profile button (`class="ic"`, `aria-label={copy.profileToggle}`, `aria-pressed`, `data-tip`, ref `profile`), `.mh-sep`, panel toggle; Escape returns to chat when `profileOpen`. App view state is `let view = $state<'chat' | 'profile'>('chat')` in `apps/desktop/src/App.svelte` (lines ~73-90, header ~245-252, views ~256-270). Usage CSS lives in `app.css` scoped to `.settings-pane` (`--ucols`, `.usecs`, `.uprov`, `.uwindow`, `.quiet`, `.acts`, `.note`), so wrapping the header view in a `.settings-pane` container reuses it. Tests pinning today's behavior: `settings/SettingsDialog.test.ts` (USAGE in RAIL, USAGE_HINT, pushed usage test), `settings/SettingsSearch.test.ts` (titles list, usage search), `settings/copy.test.ts`, `settings/copy.flip.test.ts`, `chat/Header.test.ts` (exact right-edge order: at(-1) panel, at(-2) sep, at(-3) profile, at(-4) sp; button count 4), `chat/copy.test.ts`, `App.tabs.test.ts` (profile toggle), `test-support/settings.ts` (openSettings passes `usage`). Phone app has no usage view; `gauge` exists in `icons/shapes.ts`.
