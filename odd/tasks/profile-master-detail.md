# Perfil master-detail redesign (desktop modal)

Branch: `fix/usage-modal-cleanup` worktree (from `origin/main` 7c99e4d, 0.15.0). Desktop web only.

## Specs

- **S1 (verbatim):** "para el perfil quiero aplicar este diseño" — reference mockup (dark modal card, master-detail):
  - LEFT column: header "Profiles 2" + "+ New" button; the profile list (selected entry highlighted with accent tint; selected row reads "Claude-CommandCode" + secondary line "In this chat · 13 agents" and a dot at right; other entry reads "CommandCode" + "13 agents · with fallback"); bottom-left a "Pin >" row.
  - RIGHT column (selected profile): header with the profile name large bold ("Claude-CommandCode"), a pill badge "In this chat", text "Default", and at far right a kebab menu (⋮) and close X; sub-line "13 agents · 2 fallbacks configured".
  - "Orchestrator" segmented (Organic | Full delegation) and "Controlled engineering" segmented (Off | On) on one row; then "Model" dropdown + "Thinking" dropdown.
  - Panel "FALLBACK" with "+ Add fallback" at right and one fallback row (model dropdown + thinking dropdown + up + down + x).
  - Panel "SUBAGENTS · 12" with "Model & thinking" and one row per subagent: agent name + model dropdown + thinking dropdown.
  - Footer: "Applied to this chat when you save." at left; "Cancel" and primary "Save changes" at right.
- **S2 (verbatim):** "lo de que predeterminado solo se vea cuando abro el perfil, que opinas de eso? deberia verse tambien en las opciones de la izquierda o asi esta bien el diseño?"
  Decision (accepted recommendation): the Default / Predeterminado tag is visible in the left list too (in the profile's secondary line, neutral tone), and the right header keeps "Default" as context of the open profile.
- **S3 (behaviour fixed by the mockup):** one draft for the selected profile; "Save changes" writes the selected profile's pending changes and applies it to this chat (session apply) after the save succeeds, with the existing apply-failure notice; "Cancel" discards the selected profile's draft; switching profiles keeps each profile's unsaved draft in memory (existing per-profile sparse draft model) and shows that profile's own footer state. The kebab keeps the management actions that still apply (Use in this chat for a clean draft, Use as default..., Rename..., Duplicate..., Delete...). Pin > opens the existing per-layer pin editor. No Rust/contract change: existing intents and write bundles are used.

## Tasks

- T1 — S1-S3 — Rework the Perfil modal to master-detail: left list (Profiles count, + New, rows with tags/counts and selection, Pin >), right editor header (name, In this chat, Default, ⋮, X, agents/fallbacks sub-line) with Orchestrator/Controlled/Model+Thinking, FALLBACK panel, SUBAGENTS panel, footer (note, Cancel, Save changes) wired to the existing draft/write/apply/pin/menu plumbing; remove the card-list layout; update copy EN/ES, CSS, design system docs and tests — route: worker — commit:

## Log

- L1 (verbatim): "para el perfil quiero aplicar este diseño" + the mockup image (described in S1).
- L2 (verbatim Q): "lo de que predeterminado solo se vea cuando abro el perfil, que opinas de eso? deberia verse tambien en las opciones de la izquierda o asi esta bien el diseño?" — parent recommendation: show Default in the left list too (message of the conversation); recorded as S2 decision.
- L3 (explore mxshabq8-7-38j6 evidence): modal wrapper ViewSurfaces.svelte:65-70 -> ViewModal title "Perfil"; ProfilePanel.svelte owns reads/rekey/save/apply; ProfileBody.svelte (ProfilesHeader + ProfileCard list + pins accordion); ProfileCard.svelte owns CardDraft (card-draft.ts sparse draft, writesOf order rows/mode/controlled/chain); ProfilePanel.save dispatches profileWrite per ProfileWrite then applyWrite session when apply; ProfileFoot has Save changes + Use in this chat/Save and use; usedName = bound ?? default_profile; counts profileSummary agents + with fallback; subagents = agents minus orchestrator; contract intents unchanged (SaveChatProfileMode/ControlledEngineering/Chain/Agent/New/NewChain, ApplyChatProfile, Rename/Duplicate/Delete, SaveChatProfilePin); reusable: AgentRoutePicker, ProfileMode, ProfileControlled, ProfileOrchestrator, ProfileFallback/FallbackStep, ProfileAgents, ProfileMenu (z-index 50 above modal), ProfileCreate, ProfilePins/PinEditor, ProfileConfirm; tests ProfilePanel.*.test.ts, ProfileMenu.test.ts, ProfileAgents.test.ts, write-intents.test.ts, card-draft.test.ts, dialogs/ViewModal.test.ts, App.tabs.test.ts.
