# Managing profiles from the interface: create, rename, duplicate, delete

The maintainer, after T4 landed (2026-12-10): everything about a profile has to be manageable from
the Profile tab, with no terminal. Today the tab EDITS what exists - the orchestrator mode, the used
profile's chains, its pins and each agent's model and thinking - and nothing else: a profile, an
agent row or a fallback chain that does not exist yet can only be created in the terminal, and the
app says so in its own copy ("type /gentle:profiles there to edit, create and switch profiles").

Verified against the owner's own code (gentle-pi 5.3.0, read 2026-12-10; this is the ground the whole
feature stands on):

- `set_config` of the `profiles` store does NOT require a profile to exist: the document is validated
  and replaced as given (`lib/desktop-rpc-config.ts:786` `planProfilesWrite`). A NEW profile name, a
  NEW agent key inside an existing profile and a NEW chain key in `profile_fallbacks` are all
  accepted (`:811` `planFallbacksWrite`). The app's own `UnknownProfile`/`UnknownChain` refusals are
  therefore THIS app's rule, not the store's.
- What the store DOES require, and what makes a careless create fail with `invalid_data`:
  the document must already be in the owner's canonical form - `normalizeProfilesFile(data)` must
  equal `data` exactly (`:786-800`), with no drop counted in `hasNormalizationDrops` (`:776`).
  Unknown members in a row, unknown top-level keys, an alias instead of `thinking`, an empty string
  where a member is absent, a `kind`/`version` mismatch, or an `active` naming a profile that does not
  exist all answer `invalid_data`. The document this app already sends is the child's own `verbatim`
  from `get_config`, so it IS canonical; a create must keep it canonical by ADDING a valid key and
  changing nothing else.
- Name rules the store enforces: a profile name matches `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$` and is not
  `__proto__`, `constructor` or `prototype` (`lib/agent-profiles.ts:77-80`, `:116`); an agent key matches
  `^[A-Za-z0-9._:@/+%-]+$` (`lib/model-routing-authority.ts:39`); a chain key is `*` or a safe agent key,
  at most 8 steps, no repeated model (`lib/model-fallback-store.ts:14-76`).
- `set_config` does NOT maintain the neighbours of a rename or a delete: it does not follow fallbacks
  (`followProfileFallbacks`/`followProfileRename` exist at `lib/model-fallback-store.ts:127-148` but only
  the terminal calls them, `extensions/gentle-ai.ts:6874`), it does not move or clear a pin, and an
  `active` left naming a removed profile makes the whole write `invalid_data`. A delete therefore has to
  keep `active` valid and deal with the pin and the chains ITSELF, in the same or a following write.
- `pins` is the ONE store with an existence prerequisite: a pin naming a profile the profiles store does
  not define answers `invalid_data` (`desktop-rpc-config.ts:839-846`).
- `clear_profile_binding` exists (`lib/desktop-rpc-profile-binding.ts:22`); this app has no command for
  it yet.
- There is no `create_profile`, `rename_profile`, `duplicate_profile` or `delete_profile` RPC: the
  terminal writes `profiles.json` directly (`extensions/gentle-ai.ts:6827`, `:6849`, `:6872`, `:6925`).

## Specs

- S1 From the Profile tab the user can CREATE a profile: one name, validated with the store's own rule
  (`^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`, never `__proto__`/`constructor`/`prototype`, never a name the
  document already records), written as a new key in the `profiles` document with the rest of the
  document byte-identical. It STORES the definition and never applies it.
- S2 Agent rows are NOT created from the tab, one by one. A NEW profile is born with the same agent KEYS as
  the profile the chat uses, each row the empty object `{}` (L5 a, L6), taken from the store's own document,
  never from the page. The maintainer's ruling (L3): the profile's agents are
  already defined, and the tab only configures each one's model and thinking (T4). A create therefore
  never invents an agent row, and the delete's evidence still counts the rows the profile carries.
- S3 From the Profile tab the user can ADD a fallback chain to any profile whose own chains it can
  already edit: the chain key is `*` or a safe agent name, at most 8 steps, no model twice, and the
  chains STORE is written with the rest of its document byte-identical.
- S4 A create that the owner would refuse is refused BEFORE a request exists, with the reason in the
  user's words, and nothing is written: a name the store's pattern rejects, a name already taken, an
  empty chain step, a repeated model, a chain key already taken. The owner's own `invalid_data` is
  still the authority: it is shown and nothing changes.
- S5 The user can RENAME, DUPLICATE and DELETE a profile from the tab.
  - Duplicate writes the whole profile under a new name, in one `profiles` write.
  - Rename writes the profile under the new name (new key, old key removed) AND moves its chains in
    `profile_fallbacks` AND follows (`moves`) or clears the pin that names it, so no neighbour is left
    naming a profile that does not exist.
  - Delete removes the profile, and: `active` never ends up naming a profile that does not exist (the
    delete that would do that is either refused or writes a valid `active` in the same document), the
    profile's chains in `profile_fallbacks` are removed in their own write, and a pin naming it is
    cleared. A delete asks first, in the app's own words, and names what it will remove.
- S6 The profile the global layer uses (`active`) can be chosen explicitly from the tab, as a write of
  the `profiles` document with only `active` changed, without going through "make default" and its
  confirmation. The two actions stay distinct: choosing the default is not applying a profile.
- S7 `clear_profile_binding` is offered for a chat that is bound: one action, one honest line when the
  owner refuses, and the tab re-reads.
- S8 Nothing else changes: the existing edits (mode, chains of the used profile, pins, an agent's model
  and thinking), the apply path, the Separado home and every read behave exactly as today. A create
  never applies and never touches a running chat.
- S9 Every failure is local: `revision_conflict`, `invalid_data`, `profile_apply_busy`, `read_only`,
  no answer -> nothing changes, the tab says in one line what did not happen and shows the re-read
  truth. Copy bilingual EN/ES.

## Tasks

- [x] T1 (S1, S4) create a profile: DELIVERED. The core rule and builder
      (`crates/gentle-core/src/rpc/config_store/profile.rs`: the store's pattern, the three reserved names
      checked BEFORE the pattern, `Taken`), the runtime twin `save_chat_profile_new` (the child's
      `verbatim`, that store's `writeRevision`, re-read, never `apply_profile`), the seam
      (`SaveChatProfileNew` -> `ChatCommand::SetChatProfileNew` -> `Outcome::ChatNewProfile` ->
      `Ran::chat_new_profile`, its OWN `new_profile_failed` slot) and the web dialog (`new-profile.ts`
      rule, `create-copy.ts` EN/ES, `ProfileCreate.svelte` wired from `ProfileHead`). The written profile
      is `{}`, exactly what the terminal's own `createProfile(file, name, {})` writes. The footer's copy
      that sent the user to the terminal was corrected in place.
- [x] T2 (S3) add a fallback chain: DELIVERED. `validate_new_chain`/`with_new_chain` beside
      `with_profile_chain` (key `*` or an agent the profile records, `Taken` never replaced, the profile's
      entry created in `profile_fallbacks` when missing, steps through `validate_chain`), the runtime twin
      `save_chat_profile_new_chain` (the FALLBACKS store's `writeRevision`, never `apply_profile`), the seam
      with its own `new_chain_failed` slot, and `NewChain.svelte` inside the existing chain area.
- [x] T3 (S5) rename, duplicate and delete: DELIVERED. Core builders (`config_store/manage.rs`), the runtime
      (profiles write first, each later write with its own store's `writeRevision`, a failing step stops and
      re-reads, never `apply_profile`), the seam (one `manage_notice` slot naming action and step) and the web
      (a per-profile menu and three dialogs on the app's card). Independent verify: S4, S5, S8, S9 met, no
      blocker; its two advisories fixed (no promised retry; every naming pin layer named). Delete observed
      accepted by the owner (L12 a).
- [x] T4 (S6) choose `active` explicitly: DELIVERED. `with_active_profile` (only `active` changed, unknown name
      refused), `save_chat_profile_default` (profiles `writeRevision`, re-read, never `apply_profile`), reported on
      the manage line (action `default`), and "Marcar como predeterminado" in each profile's menu, not drawn on
      the profile that already is the default.
- [x] T5 (S7) clear the session binding: DELIVERED. `profile_binding.rs` (gentle-pi 5.3.0's
      `clear_profile_binding`, pinned with the owner's frames), `clear_chat_profile_binding` (re-read when
      answered), its own `binding_failed` slot, and "Quitar de este chat" beside the head's line, drawn only when
      the chat is bound. Wording from the owner's own `/gentle:profiles clear`: new launches only, the live
      orchestrator is unchanged.
- T0 design: the create / rename / duplicate / delete screens, one artboard, approved on the canvas
  before T1. Route: parent plus the design skill.
- [x] T6 (L12-L27) the redesign of the Profile tab, implemented from the approved artboard
      design/profile-tab-redesign/01-profile-tab.html (handoff 2026-12-12), in three slices:
  - [x] T6a the tab reordered and its actions put right, web only: DELIVERED and verified by the parent
        (fmt, clippy -D warnings, gentle-desk-app green, eslint 0, svelte-check 0, vitest 203 files). The band, the
        cards in the artboard order, kind-filtered menus, the card's profile on every apply, the reusable
        ProfileTip, and the dead cluster (9 components + 4 copy keys) deleted. Owed to the artboard: the quiet
        "predeterminado" tag on the default card, which joins T6b. the "Este chat" band (name, "predeterminado"
        tag when unbound, the approximation as the name's tooltip); the top orchestrator/fallback block, the
        top mode switch and apply buttons, "Quitar de este chat", the terminal footer and every New chain / other
        chains control leave; each card's head and menu filtered by kind (L27) with "Usar en este chat" and
        "Usar como predeterminado…" acting on THAT card's profile (L17, the default being the full apply with the
        owner's confirmation, L22); every explanation an accessible tooltip (L26). Test: applying a profile other
        than the used one sends that profile.
  - [x] T6b one draft per card (L20, L24): DELIVERED and verified by the parent (fmt, clippy -D warnings,
        gentle-desk-app green, eslint 0, svelte-check 0, vitest 206 files). The sparse draft (card-draft.ts), the
        foot (count, Cancelar, Guardar cambios; Usar en este chat on other cards), save-then-apply on the used
        card with its failure line, the bundles in writesOf (profiles first, fallback last) and the owed
        "predeterminado" tag on the default card. Known: the apply of save-then-apply is sent even when a bundle
        write failed (dispatch_intent answers nothing to gate it); every failed write keeps its own line. the card opens with Orquestador and Fallback (pickers), then the
        subagents without the orchestrator row, then the mode; one foot with "N cambios sin guardar", Cancelar,
        Guardar cambios and, on other profiles, "Usar en este chat" / "Guardar y usar en este chat". Saving writes
        the profiles document once (orchestrator, subagents, mode) and the orchestrator's fallback chain; on the
        card in use it then applies to this chat, with its own line when the apply fails after the save.
  - [x] T6c remove what the redesign leaves unused: DELIVERED. The unbind command (T5) and the
        definition-only default (T4's `with_active_profile`) are gone with their whole path - core, runtime,
        `ChatCommand`, the seam, the web intents, the regenerated bindings and their tests - together with the
        six copy keys T6b left dead and the two manage-menu keys nothing draws. The FULL default apply
        (`apply_profile` mode `default`, "Usar como predeterminado...") and every other write stay (L29).

## Log

- L1 (2026-12-10, the maintainer, verbatim): "dalea mergea, falta trabajar en que quede funcional por
  completo que se pueda manejar de ahi todo lo que es perfil sin tener que abrir una terminal".
- L2 (parent, 2026-12-10): the owner's code read (gentle-pi 5.3.0 at
  C:\Users\josep\AppData\Roaming\npm\node_modules\gentle-pi) established the ground above: creation IS
  reachable through `set_config` (no existence precondition), the canonical-form rule is what makes a
  careless write fail, and rename/delete carry neighbours that `set_config` does not maintain. This
  is a CODE reading, not a runtime observation; the runtime proof is owed with a real child, with the
  maintainer's approval before any real command runs.
- L3 (2026-12-10, the maintainer, on the artboard's own comment, verbatim): "esto no va, ya que los
  agentes ya son definidos, uno solo configura el modelo y el pensamiento". S2 rewritten and the
  "Agregar agente" affordance removed from the artboard: the tab creates PROFILES, and an agent row's
  model and thinking are the only thing it sets on them (T4). The owner's store would accept a new
  agent key, but this app does not offer it.

- L4 (parent, 2026-12-10): T1 delivered and verified by the parent (fmt, clippy -D warnings, gentle-core
  369, gentle-runtime 422, gentle-app 256, gentle-desk-app 766, profile vitest 213, eslint 0,
  svelte-check 0). Look unchanged, as the maintainer ruled: the action sits beside the profile's name and
  the dialog reuses the app's own card. Owed before this is called complete: the runtime proof with a
  real child (a create accepted by the owner's canonical-form rule), which needs the maintainer's
  approval for the command, and a real-window look at the dialog.
- L5 (2026-12-12, the maintainer, real window): "si se creo mira" - a profile created from the tab
  ("Perfil-Prueba") was ACCEPTED by the owner through the real child: the runtime proof L4 owed is
  observed. Two findings from the same window:
  (a) the created profile is `{}`, "0 agentes", and with agent rows not creatable from the tab (L3) it
  cannot be configured at all - a dead end. The maintainer's ruling: a new profile is born WITH THE SAME
  AGENTS, WITHOUT A MODEL ("Mismos agentes, sin modelo"). Whether the owner keeps an empty row `{}`
  verbatim is being checked in its code before it is built. The dialog's line "Podrás agregarle agentes
  y cadenas en esta misma pestaña" contradicts L3 and must change.
  (b) the dialog's primary Save looks disabled on hover ("al poner el mouse sobre el boton se pone de ese
  color"): the hover rule washes the accent out; it must darken like the app's other primary buttons.
- L6 (parent, 2026-12-12): checked in the owner's code before building L5(a). An empty agent row `{}` is
  KEPT verbatim (`lib/model-routing-authority.ts:85-87` returns `{}` for an empty object; no
  `droppedAgents`, so `set_config` accepts it), and it is exactly how the terminal's own editor writes
  an agent left to inherit (`extensions/gentle-ai.ts:5042-5060`). So a new profile is written as
  `profiles.<name> = { <agent>: {}, ... }` with the SAME agent keys as the profile the chat uses, and the
  tab's existing model/thinking editor (T4) fills them. A row with only `tier` is dropped unless the tier
  is `standard` or `fast` - irrelevant here, since a new row carries no tier.
- L7 (parent, 2026-12-12): T2 verified by the parent (fmt, clippy -D warnings, gentle-core, gentle-runtime,
  gentle-app and gentle-desk-app with 0 failures, eslint 0, svelte-check 0, vitest 193 files green). Not
  seen in a real window yet. The create dialog's hover defect (L5 b) is still open in ProfileCreate.svelte;
  the new chain dialog already darkens on hover.
- L8 (parent, 2026-12-12): L5 a, L5 b and the dialog copy DELIVERED and verified by the parent (fmt, clippy
  -D warnings, gentle-core, gentle-runtime, gentle-app and gentle-desk-app with 0 failures, eslint 0,
  svelte-check 0, vitest 193 files). Only the used profile's NAME travels; the runtime reads its agent keys
  from the profiles document. FOUND while verifying: the agent table and the chains are editable ONLY for
  the profile the chat uses (`ProfileBody.svelte`: `profile.name === editable`), so a freshly created
  profile would still show its `{}` rows read-only - the same dead end by another door. Next slice: every
  profile's rows and chains are editable from the tab; each write already names its profile and only
  STORES the definition, so editing a profile the chat does not use applies nothing.
- L9 (parent, 2026-12-12): L8's edit gate CLOSED and verified by the parent (fmt, eslint 0, svelte-check 0,
  vitest 195 files). Every profile the tab lists edits its agent rows, its existing chains and adds new
  chains, each write named by ITS profile; the mode switch, "Usar en este chat" and "Hacer predeterminado"
  stay on the profile the chat uses. No Rust change was needed: the three runtime writes key into the
  store by the profile name they receive. A failure line is drawn on the profile that failed only.
- L10 (2026-12-12, the maintainer, real window, verbatim): "no se puede eligir nada porque no aparece nada"
  - the model and thinking pickers opened as an empty bar with a scrollbar. ROOT CAUSE: the picker's panel
  was `class="popover"`, and app.css has a GLOBAL `.popover` (the composer's picker) with `bottom` and
  `right`; the component's own rule set `top`/`left` but never unset `bottom`, so with both `top` and
  `bottom` the panel's height collapsed to zero. jsdom has no layout, so every test passed. FIX: the
  panel's class is its own (`route-pop`), and the profile card (`ProfileGroup .group`) no longer has
  `overflow: hidden`, which would have cut the panel of the lower rows at the card's edge; the head carries
  the card's inner radius so its hover fill still follows the corners.
- L11 (2026-12-12, the maintainer, after the picker fix showed every option): two rulings.
  (a) The agent pickers stay inline selectors, not a modal; the MODEL picker gets a search box ("Sí, solo
  en modelo"): focus goes to it on open, arrows move, Enter picks, Escape closes. The thinking picker keeps
  its seven levels with no filter. The composer's model chip already filters, and design/profiles-editor
  06 state 3 drew the box.
  (b) Deleting the profile that is the default (`active`): the delete dialog ASKS which profile becomes the
  default before it confirms ("Preguntarme en el momento"), and the same `profiles` write sets that
  `active`, so the store never names a profile that does not exist.
- L12 (2026-12-12, the maintainer, real window, verbatim): "si se elimino bien, otra cosa lo de orquestador
  y fallback del perfil falta que tambien se puede cambiar, tambien toca analizar la interfaz y realizar un
  rediseño cuando todo ya este implementado porque lo de editar en la terminar habria que eliminar y tambien
  mejorar la organizacion, como tenias en el diseño que me enseñaste pero prefiero que todo este implementado
  bien y luego solo nos concentramos en el rediseño, tambien los boton de usar en este chat y hacer
  predeterminado toca mejorar la informacion, lo del orquestador y fallback que esta al principio toca
  eliminar porque eso va en los perfiles porque eso es de cada perfil o no es asi?"
  Findings and rulings:
  (a) DELETE observed accepted by the owner through the real child ("Perfil-Prueba" removed): the runtime
  proof T3 owed for delete is observed. Rename and duplicate are still code-reading only.
  (b) The ORQUESTADOR / FALLBACK block at the top of the tab is a read-only SUMMARY of the profile in use:
  the orchestrator is that profile's `orchestrator` agent row, the fallback the first step of its chain.
  Both are already editable inside the profile's own card (T4's agent table and the chain editor / New
  chain). The maintainer is right that they belong to each profile: in the redesign the top block goes.
  (c) ORDER, the maintainer's ruling: finish the implementation first (T4 default explicitly, T5 clear the
  binding), THEN one redesign pass over the whole tab: remove "Editar en la terminal", reorganise the tab as
  the design shown on the canvas suggested, remove the top orchestrator/fallback block, and improve what
  "Usar en este chat" and "Hacer predeterminado" explain. The redesign is design-first: one artboard,
  approved on the canvas, before any change.
- L13 (parent, 2026-12-12): T4 and T5 verified by the parent (fmt, clippy -D warnings, gentle-core 435,
  gentle-runtime 480, gentle-app 256, gentle-desk-app 839, eslint 0, svelte-check 0, vitest 206 files). Every
  task of this feature is now delivered; the real-child proof is observed for create and delete, and owed for
  rename, duplicate, the default choice and the unbind. Next: the redesign (L12 c), design-first.
- L14 (2026-12-12, the maintainer, real window: two screenshots): "Perfil-Prueba2" was created with "13
  agentes" (a new profile is born with the used profile's agents, observed), and each profile's menu shows
  Marcar como predeterminado / Renombrar / Duplicar como "<name>-copia" / Eliminar. PR #227 merged (0893ca0):
  every task of this feature is delivered. The same screenshots show what the redesign (L12 c) must fix: four
  blocks pile up above the profiles (this chat, the unbind with a three-line explanation, the orchestrator/
  fallback summary, the mode switch), the footer still sends the user to the terminal, and two actions overlap
  in name and meaning: "Hacer predeterminado" (`apply_profile` mode `default`: gentle-pi applies the profile
  globally and, in a pinned repo, may re-pin instead) and "Marcar como predeterminado" (a definition write of
  `active` only). The redesign must make that distinction clear or reconcile it, not just move it.
- L15 (2026-12-12, the maintainer, verbatim, on what the redesign must fix about the orchestrator and the
  fallback): "ya si que si estan los dos pero el orquestador esta entre los agentes, este debe estar de primero
  para escogerse, y el fallback esta en español dice cadena de respaldo y no es un selector ya que es un input,
  y debajo de cadena de respaldo dice orwuestador, arriba antes de la tabla de subagentes en el perdil debe haber
  la seccion para escoger el orquestador y el fallback". Rulings for the redesign: each profile card opens with
  its own ORCHESTRATOR (model + thinking pickers) and FALLBACK (the `orchestrator` chain, chosen with the SAME
  pickers, never a free-text input), labelled "Fallback"; the `orchestrator` row leaves the subagents table; the
  loose "orchestrator" key under the chain heading goes. Passed to the artboard worker while it was drawing.
- L16 (parent, 2026-12-12): the redesign artboard is design/profile-tab-redesign/01-profile-tab.html (one
  proposal, 11 states), drawn from the implemented tab and covering L12 c, L14 and L15. Order by task: Este chat
  -> Todo gentle-pi -> Perfiles -> Espacio de trabajo. Each profile card opens with Orquestador and Fallback
  (pickers, the first chain step labelled "Fallback"), then the subagents without the orchestrator, then the
  mode, then other chains. The default/apply overlap is resolved as "defining is not applying": "Usar como
  predeterminado" (only `active`) in the profile's menu, and "Aplicar en todo gentle-pi..." (the old "Hacer
  predeterminado", `apply_profile` mode `default`) in its own band. One deviation from L12 c, stated in the
  artboard: that global band sits between the chat and the profiles, not at the end. Awaiting the maintainer's
  approval on the canvas; nothing is implemented until then.
- L17 (2026-12-12, the maintainer, verbatim): "una duda, en "..." de los perfiles solo se puede asignar
  predeterminado pero como hago para elegir ese perfil para usarlo en el chat?". VERIFIED DEFECT in the shipped
  code, not only in the artboard: "Usar en este chat" and "Hacer predeterminado" always apply the profile the
  chat ALREADY uses (`ProfilePanel.svelte` sends `applyWrite(chat, used.name, mode)`), so no other profile can be
  chosen for the chat - they date from when the tab drew a single profile. Ruling for the redesign: each card of a
  profile not in use gets "Usar en este chat" in its head; each profile's menu gets "Aplicar en todo gentle-pi…";
  both act on THAT card's profile; the separate global band goes, and the "Este chat" band keeps only the name,
  its tag and the unbind. The implementation of the redesign must send the card's profile, with a test that a
  profile other than the used one is the one applied.
- L18 (2026-12-12, the maintainer, canvas comment 2sbuyeic on the "solo este chat" tag, verbatim): "Elimina, ya
  arriba dice ESTE CHAT, se sobre entiende que este chat usa este perfil". The bound tag leaves the "Este chat"
  band; "predeterminado" stays only when the chat is not bound and follows the shared default (different
  information). In the profiles list, a quiet "en este chat" mark still tells which card is the one in use.
- L19 (2026-12-12, the maintainer, canvas comment 42216ggp on "Otras cadenas · Nueva cadena…", verbatim): "a
  veer esto de nueva cadena no debe existir, cada perfil se configura con los mismos subagentes, orquestador,
  fallback para que es esto de nueva cadena". Ruling: the tab edits ONE fallback per profile, the orchestrator's
  (the chain keyed `orchestrator`), in its own section; "Añadir fallback" creates it when missing (T2's write,
  with the key fixed to `orchestrator`, no key picker). The "New chain" action and the subagents / `*` chains
  area leave the tab. Chains a file already holds for other keys are never deleted or rewritten (every write
  keeps the verbatim document); the tab just does not draw or create them. The card summary reads "con
  fallback / sin fallback".
- L20 (2026-12-12, the maintainer): asked "si modifico el perfil que estoy usando en un chat automaticamente se
  aplica? no debo dar a un boton?", then ruled (verbatim) "entonces no deberia ser un boton llamado "Usar en este
  chat" y no deberia ir afuera, deberia ir abajo al ultimo del perfil y deberia decir como aplicar cambios o
  guardar cambios", and picked "Guardar cambios + Aplicar en este chat". VERIFIED in gentle-pi 5.3.0's code: a
  profile edit does NOT reach a running chat. A bound chat launches subagents from the SNAPSHOT its bind entry
  stored (`session-profile-freeze.ts:272`, `gentle-agents.ts:2702,2778`) and only shows a drift notice; its
  live orchestrator is the snapshot's too; a chat on the default FREEZES the profile at start; nothing re-applies
  on a `config_changed`. The one exception: the orchestrator's fallback chain is read from
  profile-fallbacks.json at use time (`model-fallback-notice.ts:52`, `orchestrator-fallback.ts:47`), so an edit
  of it reaches the next fallback without an apply. Ruling for the redesign: ONE draft per profile card (its
  orchestrator, fallback, subagents and mode); at the card's foot "N cambios sin guardar" with Cancelar /
  Guardar cambios (stores everything, applies nothing) / Aplicar en este chat (`apply_profile` session on THAT
  profile). On the card in use, after a save the chat has not applied, the apply is emphasised with one line.
  The head's "Usar en este chat" and its strip go; the per-section Guardar/Cancelar go.
- L21 (2026-12-12, the maintainer, canvas comment 496hl4gt on the "Este chat" band, verbatim): "Eliminemos lo de
  quitar chat ya que abajo en los perfiles elijo cual quiero cambiar y hacer predeterminado asi que quitar y luego
  bajar a elegir uno no esta bien mejor de una vez bajar y elegir uno para cambiar y de ahi se cambia". Ruling:
  "Quitar de este chat" (T5's unbind) leaves the tab. Changing this chat's profile is ONE step: "Aplicar en este
  chat" at the foot of the chosen card, which replaces the binding. The "Este chat" band keeps the name (and
  "predeterminado" when unbound) and one approximation line pointing to the cards. The redesign's implementation
  removes the unbind UI; whether to keep or remove its command and runtime path is decided then (it costs nothing
  unused, but dead code is not kept by default).
- L22 (2026-12-12, the maintainer): asked what "Aplicar en todo gentle-pi" is; after the explanation (it is the
  old "Hacer predeterminado", `apply_profile` mode `default`: writes `active`, rewrites models.json /
  subagents.json / agent frontmatter, sets the default orchestrator in settings.json, asks the owner's
  confirmation, re-pins in a pinned repo, and does not change open chats; for NEW app chats it is nearly the same
  as writing `active` alone, which is what made the two menu items confusing) ruled: ONE option, "Usar como
  predeterminado" doing the FULL apply. The definition-only default choice (T4's `with_active_profile`) leaves
  the tab; the redesign's implementation decides whether its command stays as unused code (default: remove).
- L23 (2026-12-12, the maintainer, verbatim): "que te parece si en "..." tambien metelos lo de escoger este perfil
  para este chatt porque vi que eliminaste el boton para eso". The button had moved to the card's foot (L20), not
  gone; the request still stands on its own merit: the foot is only reachable with the card open. Ruling: each
  profile's menu gains "Usar en este chat" as its FIRST item (`apply_profile` session on that profile, applies
  the SAVED profile, not drawn on the profile in use), and the foot's button takes the same name ("Guardar y usar
  en este chat" while the card's draft is dirty).
- L24 (2026-12-12, the maintainer, verbatim): "a ver cuando edite el perfil que estoy usando debo darle a guardar
  y luego a aplicar cambios? creo que si el usuario guarda de una vez debe aplicarse o no?". Ruling: on the card
  of the profile THIS chat uses, "Guardar cambios" saves AND re-applies it to this chat in one step
  (`set_config` writes, then `apply_profile` session on that profile), with one line saying so; no separate apply
  button there, and L20's "saved but not applied" state goes. Other profiles' cards keep "Guardar cambios"
  (stores only) and "Usar en este chat" ("Guardar y usar en este chat" while dirty). Stated limit, from
  gentle-pi's snapshot rule (L20): other open chats on the same profile keep their copy until applied there.
  Implementation note: the save-then-apply is two channel calls; if the apply fails after the save succeeded,
  the line must say the profile was saved but this chat was not updated.
- L25 (2026-12-12, the maintainer, canvas comment ysut13ec, asking whether the "Aproximado: el archivo de sesión…"
  line is part of the design or a note): it is shown in the app today (profiles-editor L9 labelled the session-
  file read as an approximation). Ruling: the line leaves the view; the approximation stays as a tooltip on the
  profile name in the "Este chat" band, reachable by keyboard (accessible description), and the "para
  cambiarlo…" hint goes (the menu and the card foot already offer it).
- L26 (2026-12-12, the maintainer, canvas comment n81tidlb on a menu item's explanatory note, verbatim): "todo
  texto asi que sea tooltip". A RULE for the whole tab: every explanatory text (menu item notes, consequence
  lines under buttons, section hints, "Se guarda en el perfil…" notes, the "Detalle" disclosures) becomes a
  tooltip on the control it explains, with an accessible description so it is not hover-only. What stays
  visible because it is state or evidence: "N cambios sin guardar", failure and partial-failure lines, dialog
  validation errors, the delete dialog's list of what goes, the owner's confirmation text, labels and values.
- L27 (2026-12-12, the maintainer, canvas comment r5d0bepe on the ⋯ of the profile that is the default and in
  use): "en el perfil que tengo como predeterminado y en este chat, no aparece alguna opcion valida en los tres
  puntos…". An artboard defect (only one card's menu was wired; the shipped app draws every card's menu). The
  menu's items by card kind: in use -> no "Usar en este chat"; default -> no "Usar como predeterminado…";
  Renombrar…, Duplicar… and Eliminar… always (Eliminar of the default asks for the replacement default, L11 b).
- L28 (parent, 2026-12-12): the maintainer handed off design/profile-tab-redesign/01-profile-tab.html for
  implementation (gentle_design implement). T6 opened in three slices (T6a, T6b, T6c). The artboard and the
  rulings went to main as their own PR (#228); the code lands per slice.
- L29 (2026-12-12, parent): T6c delivered, and dead code is not kept (L21, L22). REMOVED, each proven unused
  before it was deleted:
  (a) T5's unbind command: `crates/gentle-core/src/rpc/profile_binding.rs` (+ its `mod`/`pub use`),
      `ChatRuntime::clear_chat_profile_binding` and `ChatBindingClear`, `ChatCommand::ClearChatProfileBinding`,
      `UiIntent::UnbindChatProfile`, `Outcome::ChatProfileUnbind`, `Ran::chat_unbind`, `note_chat_unbind` /
      `note_chat_unbind_unstarted`, both no-host arms, the spawn-failure fold,
      `ChatProfileView::binding_failed`, `apps/desktop/src-tauri/tests/chat_profile_unbind.rs`,
      `crates/runtime/src/chat_runtime/tests/unbind.rs`, the `chat_seam` fake's `ChatUnbind`, the web's
      `unbindWrite` and `binding_failed`, and the regenerated bindings. The tab had drawn none of it since
      T6a (L21 removed the UI): `grep -rn "clear_profile_binding|ClearChatProfileBinding|UnbindChatProfile|
      ChatProfileUnbind|chat_unbind|binding_failed|ChatBindingClear" crates apps` matched only the definition
      sites, the seam and the tests above, and nothing else.
  (b) T4's definition-only default: `with_active_profile` (manage.rs + the `config_store.rs` re-export),
      `save_chat_profile_default` and `write_profile_default`, `ChatCommand::SetChatProfileDefault`,
      `UiIntent::DefaultChatProfile`, `ChatProfileManageActionView::Default`, `Ran::chat_default`,
      `note_chat_default` / `_unstarted`, its no-host arm and fold, `tests/chat_profile_default.rs`,
      `crates/runtime/src/chat_runtime/tests/default.rs`, the web's `defaultWrite`, and the `default` branch of
      the manage notice copy. L22 kept ONE default action and it is the full apply: `apply_profile` mode
      `default` (menu "Usar como predeterminado...", `ProfileConfirm`, `Ran::chat_apply`) is untouched, as are
      applying to this chat, create, rename, duplicate, delete, save agent/chain/mode/new-chain, pin, the
      manage notices and the save-then-apply. Evidence: `grep -rn "with_active_profile|
      save_chat_profile_default|ChatProfileDefault|SetChatProfileDefault|chat_default|DefaultChatProfile|
      ChatProfileManageActionView::Default" crates apps` matched only the sites above.
  (c) The six copy keys T6b left drawn by nothing - `agentSave`, `agentCancel`, `agentNote` (agent-draft.ts),
      `chainSave`, `chainCancel`, `chainNote` (chain-copy.ts) - and `markDefault` / `markDefaultNote`
      (manage-copy.ts), whose item the redesign replaced with the full apply. Evidence:
      `grep -oE "copy\.[a-zA-Z]+" apps/desktop/src/profile/*.svelte | sort -u` never lists them, and
      `grep -rn "agentSave|agentCancel|agentNote|chainSave|chainCancel|chainNote|markDefault"
      apps/desktop/src` matched only their own definitions and pins.
  Every removal was RED first: after the core contract went, `cargo build -p gentle-runtime` failed with
  `E0432: unresolved import gentle_core::rpc::config_store::with_active_profile` and
  `E0432: unresolved import gentle_core::rpc::profile_binding`, and the committed bindings test failed until
  they were regenerated (`GENTLE_DESK_REGEN_BINDINGS=1 cargo test -p gentle-desk-app --test
  contract_bindings`). Verified after: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, gentle-core 415, gentle-runtime 460, gentle-app 256, gentle-desk-app 806, eslint 0, svelte-check
  0, vitest 206 files / 1670 tests.
- L30 (2026-12-12, the maintainer, real window, verbatim "todo funciona bien, continuemos"): the redesigned
  tab is APPROVED. Three presentation fixes shipped during the look, each from a real-window screenshot:
  #230 (the tooltips sized to their text and edge-anchored), #231 (the ⋯ menu stacking its items vertically).
  With L28-L29 (the three implementation slices, PR #229 merged 1a1a8e6) the feature is CLOSED in its ruled
  scope. Still owed, and only owed as observation: rename, duplicate, the full default apply and the
  save-then-apply have code-level verification (builders, runtime tests over the scripted child, the seam
  suites) but no real-child observation; create and delete are observed (L5, L12). The redesign's T6a-c are
  delivered; no open task remains in this document.
- L31 (2026-12-14, the maintainer, verbatim): "si lo probe y funciona" - asked
  about the real-child observations still owed by L13 and L30 (rename,
  duplicate, the default choice/apply and the unbind, against a real gentle-pi
  child), the maintainer reports having tested them in the real app and that
  they work. The gap those entries recorded is closed by the maintainer's own
  observation, as create (L5) and delete (L12) already were. The unbind L13
  owed left the tab in T6c (L29), so nothing of it is left to observe; L30's
  own wording also lists the save-then-apply, which this answer does not name
  and remains owed as observation.
