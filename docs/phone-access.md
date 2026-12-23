---
title: Phone access (PWA over Tailscale)
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/**
  - apps/desktop/src-tauri/src/bridge/phone.rs
  - apps/desktop/src-tauri/src/contract.rs
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/phone/**
  - apps/desktop/src/phone/contract.ts
  - apps/desktop/src/settings/PhonePane.svelte
  - apps/desktop/src/settings/PhonePushCard.svelte
  - apps/desktop/src/settings/phone-copy.ts
  - apps/desktop/src/settings/phone-slice.ts
verified: 5197460
status: current
---

# Your chats and agents, live, on your phone

Gentle Desk can open a small server on this computer, for as long as the app is open, so your phone — already on your own Tailscale network — shows your chats and their agents live, and lets you act on them: send a message, stop a run, answer a question. It also shows the sessions the app has stored on this computer but does not have open, under **History** (in Spanish, **Historial**): the phone can read one without starting anything, and **continue** one, which opens it on the computer in the background. Nothing goes through anyone's cloud: the app is the server, `tailscale serve` is the only bridge, and the bridge lives inside your tailnet. Two limits come first: **it works only while the desktop app is open on this computer**, and **the phone must be on the same tailnet, signed in with the same account**. Continuing a session has one more: it takes a slot of the computer's own live-chat limit, 6.

## Quick path

The maintainer's own path on Windows, in this order.

1. **Install Tailscale on both machines, with the same account.** The computer and the phone sign in to the same Tailscale account, so both sit on the same tailnet.

2. **Turn it on.** Settings > **Phone** (in Spanish, **Celular**), and switch on **Allow access from the phone**. The server starts at that moment, on this computer only, and the section says where it listens. It is off by default: with the switch off no port is open and nothing runs.

3. **Publish it once.** The section shows the exact line for this machine, with **Copy**:

   ```text
   tailscale serve --bg http://127.0.0.1:<port>/<prefix>
   ```

   Run it once in a terminal. The first time, Tailscale may answer with a link to enable Serve/HTTPS: open it, accept, and run the line again. If the command refuses to run, use an elevated (administrator) terminal.

4. **Open it on the phone.** The section shows the address, also with **Copy**:

   ```text
   https://<machine>.<tailnet>.ts.net/
   ```

   That is the whole address: no path, no secret. The line from step 3 already carries the secret path, and Tailscale adds it to every request before it reaches the app, so the root of your machine is what the phone opens. Opening `https://<machine>.<tailnet>.ts.net/<prefix>/` by hand would add the path twice, and the app would answer 404.

   Open it on the phone with the Tailscale app connected, then add it to the home screen: on Android Chrome the menu's **Install app** (older versions say **Add to Home screen**); in Safari on iPhone, **Share** > **Add to Home Screen**. It opens full screen, like an app.

You are done when:

- [ ] Settings > Phone says **Tailscale ready · \<machine\> · owner account verified**.
- [ ] It says **Published on your network. Open it on the phone:**, and the steps fold under **See how it was set up** — they return only when the access stops matching, for example after you change the secret key.
- [ ] The phone shows a green **Live** dot and your chats, grouped.

> The section's **See the guide** link opens this page.

## What you can do from the phone

### Watch: the screens

| Screen | What it shows |
| --- | --- |
| **Chats** (the inbox) | Every chat the app has open, in four cards: **Needs you**, **Working**, **New reply**, **Open**. A chat with nothing happening is marked **Quiet**. The list ends with one row, **History · 187**, that opens the history. |
| A chat | Its live thread, the context line (workspace · model) under the title, a **↓ N new** pill when rows arrived below the fold, and the **Chat \| Agents** selector. |
| A chat's panel | **Cambios** (changed files with their status and line counts), **Trabajos** (background jobs and their status) and **Revisión** (the receipt-driven-development mode, its live review state and the last change answer), each from that chat's own panel — never another chat's. |
| A chat's agents | Its agents under **Running** and **Finished**. |
| An agent's thread | **What it was asked**, then that agent's own rows, and the stop square while it runs. |
| **History** | The sessions stored on this computer that are **not** open, most recent first, 50 rows per page plus the real total — **50 of 187, the most recent** — and **Ver más** (Show more) under them asks the next page. Each row carries the title, the workspace's **label** and never a path, the message count and the age. Above the rows, one chip per workspace and **All** to clear it: the filter narrows the open cards and the history together, and a workspace with a chat that needs you carries a dot. The search pill searches every stored session on the computer (title and workspace, ignoring case and accents). |
| A stored session (read-only) | One page of its turns (the newest 50) under **Quick view · Latest turns**, oldest first; **Cargar anteriores** (Load earlier) on the strip asks the page older than the rows already on screen and adds it above them, so a long session is read in parts on the phone. Nothing starts — no chat, no process, no model call. |

The arrow at the top goes up one level: agent's thread, its chat's agents, that chat, the inbox; or a stored session, the history, the inbox.

### Act: the actions

| Action | How it works |
| --- | --- |
| **Send** | Type in the composer and press **Send**. It reaches that chat as if you had typed it on the computer; the desktop does not switch chats because the phone acted. To send images or documents with it, pick them with the clip first — see **Attach** below. |
| **Stop** | The button asks first — **Stop the run?** with **Stop**, **Keep working** and **Cancel**. Stopping ends what the agent is doing; what it already did stays. |
| **Stop an agent** | On an agent's thread, the stop square stops that agent only — the desktop thread bar's own stop, for the agent this screen names. The chat keeps running and its other agents are untouched. An agent that already finished is not stopped: the tap is a no-op. |
| **Model and effort** | Under the chat's thread a quiet line names the chat's model and thinking effort and, when its child reported one, its context use (**Context 12%**). Tapping it opens **Model and effort**: pick a model or an effort level for this chat (they are sent to this chat only — the desktop window stays on the chat it was on), or **Update options** to ask the chat's child for its lists again. **New chat** offers the same two choices before the first message (they come from the app's own composer catalog; **As on the computer** keeps the defaults), and they are applied before the first message goes out. |
| **Review mode** | In the **Revisión** section the switch turns the receipt-driven-development mode on or off for this repository (**clone**) or for every repository (**global**), for that chat only. The child asks for confirmation first; the phone shows its title and message verbatim and resends the change with the confirmation only after approval. A chat with no pending confirmation sends nothing. |
| **Rename chat** | In **Chat options**, **Rename** shows the chat's name in a field; **Save** writes it the way the desktop sidebar's rename does. A chat whose session file does not exist yet says so and nothing is written. |
| **Delete chat** | In **Chat options**, **Delete chat** asks first and names the chat; **Delete** removes its session file and closes the chat, as the desktop's own delete does. It cannot be undone. |
| **Answer** | When the agent asks, the question takes the composer's place: one question at a time, in the shape it came in (confirm, choose, type or edit). Answer, or **Edit** a free-text one first. |
| **New chat** | Press **+** beside the bell in **Chats**, pick one of the folders the app already knows — or press **New folder** to create one inside the chosen folder (or in your home folder when there are none yet) — write the first message and press **Start the chat**. The chat opens on the computer with that message sent, just as the desktop's own **+** opens one, and the phone lands on it. |
| **Close chat** | Open a chat's options with the three dots or by long-pressing its row, then **Close chat**. A working chat or one with a pending question asks first — **Stop and close** — because closing stops the agent. The conversation stays in **History**. |
| **Continue** (from the history) | A stored session has a dormant composer instead of a **Continue** button. Write in it — **Write to resume this session…** — and sending opens the session on the computer **and** delivers that message, in one step; the text stays on the phone through every failure and is never sent twice. **Just open** resumes it without writing anything. Either way it opens **in the background**: the chat the computer shows on screen does not change. The phone then jumps to it, and it is an ordinary open chat with **Send**, **Stop** and **Answer**. |
| **D2 diagrams** | A `d2` fenced block in a chat renders as the diagram itself on the phone instead of only its source: the computer draws it with its installed D2 CLI through `POST api/diagram` (see **Diagrams (Diagramas D2)**). The phone never installs D2 and its Content-Security-Policy is unchanged. |

### What you cannot do

- **Only the safe settings travel.** The phone can read and change the safe preferences, read account status names-only, and control phone notifications (see **Settings, account and data**). It stays deliberately closed to everything else: the phone access switch and secret prefix can never be changed from the phone, account login/logout needs the desktop terminal, updates/packages stay on the computer and installing/updating D2 stays desktop-only in **Settings › General** (the phone only renders diagrams through an already installed D2 CLI), Engram stays desktop-only, native file/sound pickers are not offered, the config folder is never opened and no absolute path, prefix or secret ever travels. The terminal stays desktop-only, profiles on the phone are read-only (see **Profile (Perfil)**: you can apply one with confirmation, but editing profiles stays on the desktop), and no request beyond the closed allowlist is reachable. Files are read-only on the phone (see **Files, folders and existing workspaces**): the phone never writes a file and neither sends nor receives an absolute path. A new chat picks a workspace the app already knows, creates a new folder through the computer's own create-folder rule, or adopts an existing folder; the phone sends a folder **name** or a relative subpath, never an absolute path — the server picks the base.
- **A queue of up to two prompts.** While a chat is working, what you send waits in the chat's own queue (the same two prompts the desktop keeps). Each queued prompt is listed above the composer with **Edit** (takes it out of the queue and puts its text in the composer) and **Drop** (discards it).
- **Notifications only for the three moments below.** The phone shows what is live while you look at it, and can also notify you with the app closed — see **Notifications (Avisos)**.

## Panel: Cambios, Trabajos and Revisión

- **Cambios.** The changed files the chat's child reports, with each file's status letter, path and added/deleted line counts, the worktree labels and whether the list was cut or its counts are still being read. Each row is the desktop Cambios tab's own projection, from that chat's own panel.
- **Trabajos.** The chat's background jobs with their status (`running`, `exited`, `stopped`, `failed`), start and end times and exit code — the desktop Trabajos tab's rows. A chat whose child answered no jobs carries none, and another chat's jobs never appear.
- **Revisión.** The review mode in effect, the layer that decided it and the two stored settings (`clone`, `global`), beside the child's live review state and the last review-mode change answer. The change never carries the confirmation token: it stays on the computer.
- **Review-mode routes.** The phone changes the switch with `POST api/review/mode` (`{"chat":"…","enabled":bool,"scope":"clone"|"global"}`) and resends a pending confirmation with `POST api/review/confirm` (`{"chat":"…"}`). Both are strict-JSON POSTs like every other action, take only the named chat (the desktop does not switch chats), answer `{"ok":true}`, and charge the same action budget; the child's confirmation or applied answer reaches that chat's next snapshot as `review.change`.
- **D2 diagram route.** `POST api/diagram` (`{"source":"…","theme":"light"|"dark"}`) renders one diagram through the computer's installed D2 CLI off the request thread and answers `{"ok":true,"svg":"…"}`. It is strict-JSON, `POST` only, charged to the same action budget, keyed by theme and source in a 16-entry cache, bounded at two renders at once and 2 MiB of SVG, and answers fixed typed refusals `424` (D2 not installed), `422` (could not be rendered) or `503` (busy/deadline) with no path, stderr or OS text.

## Profile (Perfil)

- **Read-only view.** Each chat's snapshot carries that chat's own `profile` (never the foreground chat's): the profile it bound (and whether that binding came from its session file, with the recorded origin), the workspace-wide default, every profile definition with its agents and fallback chains, the pins of that chat's worktree, how the three stores answered, and the apply state (`applying`, `apply_notice`, `apply_answer`, `apply_confirmation`). Absent until the chat's child has answered a profile read, though a synthetic apply state (a pending confirmation or notice) may already appear before the base read answers.
- **No editing on the phone.** Creating, renaming, duplicating or deleting profiles, changing a profile's mode, controlled-engineering switch, agent rows, fallback chains or pins all stay on the desktop. The phone has no route for any of them.
- **Apply with confirmation.** `POST api/profile/refresh` (`{"chat":"…"}`) asks that chat's own child for its profile. `POST api/profile/apply` (`{"chat":"…","profile":"…","mode":"session"|"default"}`) sends the desktop's own apply request with no confirmation token (`session` uses the profile in this chat; `default` makes it the global default and may ask for confirmation first). `POST api/profile/confirm` (`{"chat":"…"}`) resends that chat's pending apply with the confirmation token kept Rust-side in that chat's own work; with no pending confirmation it asks the child nothing. The confirmation prompt reaches the phone as its profile, mode, title and message, verbatim, and **never** with its token: the token appears in no request, response or snapshot. The three routes are strict-JSON `POST`s that take only the named chat (the desktop does not switch chats), answer `{"ok":true}`, share the action budget, keep the per-chat one-in-flight read/apply cap and answer the bare 404 for an unknown or unopened chat. A second refresh or apply while one is already in flight for that chat is dropped, like the desktop's own slot cap.

## Files, folders and existing workspaces (Archivos y carpetas)

- **Files tree.** `GET api/tree?workspace=<id>` lists one known workspace's files with the desktop's own Cambios explorer rule (git-aware when the folder is a worktree, ignored dotfiles included, plain walk otherwise): relative paths normalized with `/`, sorted, bounded at 20,000 with `truncated`. The answer carries no absolute path and no folder display name; an unknown workspace or a malformed, repeated, extra or overlong query value is the bare 404.
- **File viewer.** `GET api/file?workspace=<id>&path=<relative>` reads one file with the desktop preview rule: at most 512 KB (`truncated` beyond it), UTF-8 lossy text, and NUL-containing files flagged `binary` with empty content. The relative path is required, 1–1024 bytes, no control byte, not absolute or drive-prefixed, and no `..` segment; a missing file, a directory, a traversal attempt or a symlink leaving the workspace is the bare 404 `not found`. Size is never a refusal: a large file is an answer with `truncated: true`.
- **Folders listing.** `GET api/folders?workspace=<id>&path=<relative>` lists the child folders of a base folder (the home folder when `workspace` is omitted, else that workspace) plus an optional relative subpath. `path` and `parent` are relative (`""` at the base, `None` at the base's parent), `folders` are child directory names only, sorted, no files, symlinked folders skipped, bounded at 200 with `truncated`. A target missing, not a directory or outside the canonical base is the bare 404.
- **Code search.** Inside the Files tab, the **Archivos/Files · Código/Code** switch opens a search box over the chat workspace (debounced, with its own empty, no-results, cut-list, error and retry states). Each result shows the relative path, `line:column` and the matched line; tapping one opens the read-only viewer at that file and marks the matched line for text/code files (markdown files render as markdown without a line highlight). `GET api/search?workspace=<id>&q=<text>` searches one known workspace with the desktop's own search rule: literal, case-insensitive matches, each with the relative path (normalized with `/`), the 1-based line and Unicode character column, and a trimmed snippet of that line. `count` and `truncated` report how many matches came back and whether a cap cut the list (up to 200 matches, 100 matched files, 25 matches per file and 2,000 scanned files; files over 1 MiB, NUL/binary files, hidden files and folders, `node_modules`/`target`/`dist`/`build`/`out`/`venv`/`__pycache__` and symlinked folders are skipped). `q` is required, trimmed non-empty, at most 200 characters with no control byte; `workspace` is the opaque 32-hex id. A missing, malformed, repeated or extra query value, an unknown workspace, or a workspace whose folder disappeared is the bare 404 `not found`. GET/HEAD only (POST answers 405), the answer carries no absolute path, and the search runs off the request thread behind a bounded worker: busy or over the deadline answers 503.
- **Adopt an existing workspace.** `POST api/workspace/adopt` with `{"workspace"?: "<id>" | null, "path"?: "<relative>"}` (both optional; omitted/null/empty path means the base folder itself) adds an existing folder to the app's workspaces through the desktop's own `remember_workspace`, without opening a chat or moving the desktop's foreground. Strict JSON: unknown fields, wrong types, control bytes, absolute or drive-prefixed paths, `..` and paths over 1024 bytes are 400. A missing folder, a file or a target outside the base is the bare 404; a folder the computer's workspace status refuses changes nothing. Success answers `{"ok":true,"id":"<id>","label":"<label>"}` (the same opaque id and label as `POST api/workspace/create`), never a path; adopting a folder that is already a workspace is idempotent. It shares the action budget (429 when spent).

## Diagrams (Diagramas D2)

A `d2` fenced block in a chat renders as its diagram on the phone instead of only its source. The phone does not compile D2 itself — its Content-Security-Policy forbids the WASM worker/eval/new Worker the desktop renderer uses, and that policy stays unchanged — so the computer does the drawing with the installed D2 CLI, off the request thread.

| Route | Body | Answer |
| --- | --- | --- |
| `POST api/diagram` | `{"source":"<d2 source>","theme":"light" \| "dark"}` | `{"ok":true,"svg":"<svg…>"}` |

- **What the phone sends.** Strict JSON with the D2 `source` (required, trimmed non-empty, at most 8,000 characters, no control bytes other than newlines, CR and tabs) and the exact `theme` (`light` or `dark`, mapped to the desktop's D2 theme IDs 0 and 200). Unknown, missing or duplicated fields, wrong types, a wrong theme and blank/overlong sources answer `400`; the JSON body must also fit the general 16 KiB request bound (`413` past it), so a source with many escaped characters can be refused even under the character cap. `POST` only: `GET`/`HEAD` answer `405`, and any near-miss path is the bare `404`. It passes every admission layer and is charged to the shared action budget like every other action (`429` when spent, with nothing rendered and nothing cached).
- **What the phone receives.** `{"ok":true,"svg":"…"}` with the SVG printed by the CLI (at most 2 MiB). The source travels on stdin, never in argv; the CLI is called with fixed arguments (including `--allow-local-files=false`) and a minimal environment, with no shell, and stderr is never surfaced. A small LRU cache (16 entries keyed by theme and source) answers a repeated block without spawning the CLI again. At most two renders run at once.
- **Refusals** are fixed text and never carry a path, stderr or an OS error. A missing D2 CLI answers `424` **D2 is not installed on the computer** — install it on the computer from **Settings › General** (its own desktop-only Install D2 card; the phone keeps the source with the install note until the CLI is there). Invalid diagram source, a non-zero exit or an output over the cap answers `422` **the diagram could not be rendered**. A busy slot, a past-deadline render or a failure to start the renderer/CLI answers `503` **the phone cannot draw another diagram right now**.
- **Security.** The phone sends only D2 source text and one of two theme names; it never sends a path, command or argument. The CLI is the located installed program, the source is stdin data, local-file reads are disabled, the output is bounded, the child's stderr is discarded, and every answer is either the SVG or one fixed line — no absolute path, OS message or CSP change.

## Attach (Adjuntar)

- **Pick.** The clip beside the text box opens three tiles: **Fotos**, **Cámara** and **Documento**. They use the phone's own pickers — no new permissions.
- **Limits.** Up to 8 attachments per message, images and documents together, matching the desktop's own caps: each document and the whole message at most 64 MB. Documents must be PDF, txt, md, csv, json, docx or xlsx; photos are downscaled on the phone to at most 1600 px and re-encoded as JPEG before they travel.
- **Strip.** Each chosen item uploads right away: images show a `foto N` thumbnail and documents their name and size, each with its own progress bar and an **✕** to remove it. Send waits until every upload has finished and no refused item remains; a refusal says why under the composer and keeps the rest.
- **Send.** Once uploads finish, **Send** attaches the pending items to the message. If the send is refused, the text and the strip stay where they were. Documents live only in the app's own folder on the computer (`%APPDATA%\gentle-desk\phone\attachments` on Windows; `$XDG_DATA_HOME/gentle-desk/phone/attachments` or `~/.local/share/gentle-desk/phone/attachments` on Linux) and each one is deleted after 7 days.

## New chat and close chat (Nuevo chat y cerrar chat)

- **Start one from Chats.** The **+** in the header opens the **New chat** sheet. It lists only the workspaces the app already knows — the same names as the workspace chips, never a path — and starts on the chip currently filtering Chats, else the last folder you used. Pick a folder, write the first message and press **Start the chat**; the sheet shows **Opening the chat on the computer…**, cannot be submitted twice, and keeps your text if anything refuses it.
- **Refusals.** The same outcomes as continuing: the live-chat cap (**There are already 6 chats open on the computer. Close one and try again.**), a computer that could not start the chat, too many requests in a row, or no connection (**Could not reach the computer. Check the connection.**). A folder that disappeared from the computer answers **That folder is no longer on the computer.**
- **New folder.** Inside the sheet, **New folder** opens a small form: it says **Inside** and the folder that is chosen (or **Home folder** when none is, and when there are no folders yet), takes a **Folder name** and creates it on the computer, the same way the desktop's *Create a new folder* does (an existing empty folder is taken; a non-empty one or a file is refused; a name Windows does not take is refused). The new folder becomes a workspace and is selected in the sheet, so the next step is starting the chat in it. The answer carries only its opaque id and label, never a path.
- **Landed.** When the action succeeds the phone jumps to the new chat with **Chat opened on the computer** and the first message already sent; the desktop opens the new chat too, just as its own **+** does.
- **Close one.** Every chat row has three dots, and long-pressing the row opens the same **Chat options** sheet with **Open**, **Rename**, **Close chat** and **Delete chat**. Closing an idle chat happens directly; closing one that is working or has a pending question asks first because it stops the agent. The row leaves Chats with a **Chat closed** toast, and the conversation stays in **History** to resume later. Deleting asks first and ends the conversation for good.
- **Long-press labels.** Holding a control � a chat row, its three dots, or the composer's clip � shows its name in a small bubble painted with the app's own theme for about 1.5 seconds, instead of the browser's inverted tooltip or its long-press menu. A long press on a chat row still opens **Chat options**.

## Settings, account and data (Ajustes, cuenta y datos)

The phone reaches the safe subset of the app's settings through the same closed allowlist, admission layers, strict JSON bodies and shared action budget as every other action. Nothing here carries a path, the secret prefix, the config folder, the phone access switch or any credential/key.

### Read

- **`GET api/settings`** answers one `PhoneSettingsView` object: `theme`, `font`, `font_size`, `language` (`null` when none is stored), `notifications`, `terminal` and `editor` (the desktop's own preference shapes), `account` (`[{name, status, reason}]`, provider names and the shell check's status/reason only — never a value, key or token, and a reason naming a machine path is dropped), and `phone_push` (`{enabled, devices}`). Each device is the same safe `PhonePushDeviceView` the desktop Settings › Phone card draws (`label`, `created_at`, `last_push_at`, `last_result`); the endpoint, browser keys and VAPID key never travel. The view never contains an absolute path, the config folder, the secret prefix or phone access state; a reason that would name a machine path is omitted.
- **`GET api/settings/export`** answers the safe settings document the desktop's Data & backup export writes (kind `gentle-desk-settings`, schema `1`, pretty JSON): theme, font, font_size, language, notifications, terminal and editor only. Workspaces, phone access/push, window state, panel widths and credentials never travel.
- Both reads are `GET`/`HEAD` only (a `POST` answers `405`), pass every admission layer, never start a chat and are never charged to the action budget.

### Change

Every change is a strict-JSON `POST` (unknown/missing/wrongly typed/duplicated fields, unknown enum values, out-of-range numbers and control bytes answer `400` and leave the config untouched), shares the action budget (`429` when spent), answers `{"ok":true}`, and reuses the desktop's own config/phone rules so validation, clamping/defaults, persistence and view pushes agree:

- `POST api/settings/theme` `{"theme":"system"|"dark"|"Gentle"|"Gentleman-Cute"|"Gentleman-Sexy"|"light"}`.
- `POST api/settings/font` `{"font":"system"|"arial"|"verdana"|"georgia","font_size":"90"|"100"|"110"|"125"}` (`size` is accepted as the compact alias of `font_size`).
- `POST api/settings/language` `{"language":"en"|"es"|null}` (`null` clears the stored preference).
- `POST api/settings/notifications` `{"mode":"when-unfocused"|"off"}`.
- `POST api/settings/terminal` with the full `TerminalPrefsView` (`shell`, `font_size`, `scrollback`, `cursor_blink`, `cursor_style`, `right_click`); `POST api/settings/terminal/reset` with `{}` resets to the defaults.
- `POST api/settings/editor` with the full `EditorPrefsView` (`markdown_view`, `font_size`, `tab_size`, `word_wrap`, `highlight_limit_kb`); `POST api/settings/editor/reset` with `{}` resets to the defaults.
- Out-of-range terminal/editor values are `400` on the phone rather than clamped: terminal `font_size` 10–24 and `scrollback` 100–10000; editor `font_size` 10–24, `tab_size` 2/4/8 and `highlight_limit_kb` 32–1024.

### Data export and import

- `POST api/settings/import` takes the exported document itself (the same schema-1 JSON `GET api/settings/export` and the desktop export build). It validates strictly with the desktop's own import rule before touching the config: a wrong `kind`, any `schema` other than `1`, malformed JSON, unknown/unsafe fields (`workspaces`, `phone`, `window`, `panel_widths`, `credentials`, …), wrong types, unknown enum values, missing fields and out-of-range values all answer `400` and leave the config exactly as it was. A valid document applies only theme, font, font_size, language, notifications, terminal and editor in one config edit; workspaces, phone access/push, window state, panel widths and credentials are never touched. Success answers `{"ok":true}`.

### Phone notifications on the computer

- `POST api/settings/push` `{"enabled":bool}` turns phone Web Push on or off — the desktop's own `phone_push` flag. It never changes phone access (`phone_access`), never rotates the secret prefix and never touches a key while off.
- `POST api/settings/push/remove` `{"id":"<label>|<created_at>"}` removes one stored device using the exact stable key the desktop removal uses: `<label>` is the device's fixed-vocabulary label and `<created_at>` its epoch-millisecond timestamp (for example `Android · Chrome|1765000000000`). An id that matches no stored device answers the bare `404 not found` and removes nothing.
- `POST api/settings/push/test` `{}` asks the computer's existing sender to send one test notification (kind `done`, chat title `gentle-desk`); it is a no-op while push is off, runs off the request thread, and never exposes the endpoint, keys or payload.
- Deliberately absent: phone access on/off (`SetPhoneAccess`), prefix rotation, rechecking phone access, account login/logout, native pickers, updates/packages and installing or updating D2 (the phone can only render diagrams with an already installed CLI — D2 INSTALL stays desktop-only in Settings › General), Engram and every route outside this closed list. Those stay desktop-only because they change who can reach the bridge, need a terminal or desktop dialog, or manage software on the computer.

## Notifications (Avisos)

The phone can notify you even when the app is closed. Only three moments ever trigger one, and each sends the kind, the chat title and id and, when known, the workspace label — attention moments add a bounded line naming the pending dialog, never anything typed in the chat, the dialog itself or model text (see [data-classification.md](security/data-classification.md)).

| Moment | What triggers it |
| --- | --- |
| **Te necesita** (Needs you) | A confirmation dialog (yes / no) appears in a chat or agent. |
| **Pregunta pendiente** (Question pending) | A dialog asks you to choose from a list or type an answer. |
| **Terminó** (Done) | The agent finishes its turn and is not going to retry. |

For them to arrive:

- The desktop app must be **open on the computer, with internet access**.
- The phone app must be **installed on the home screen**, with permission to notify: open it, tap **Activar avisos** (Turn on notifications), and accept the browser's permission prompt.
- In Settings > **Phone** (or **Celular**), with access from the phone on, switch on **Avisar al celular** (Notify the phone). The card lists the subscribed devices and offers **Mandar un aviso de prueba** (Send a test notification).

The computer signs each notification with its own VAPID key and encrypts it for the phone; the push service (Google or Apple) only sees that a notification exists.

To turn them off:

- On the phone, tap **Desactivar avisos** (Turn off notifications).
- On the computer, tap **Quitar** (Remove) beside a device, or switch **Avisar al celular** off — off stores no subscription and sends nothing.
- Changing the secret key (**Cambiar la clave secreta**) also deletes every subscription and the notification key.

### Limits of the history

| What | What it means |
| --- | --- |
| The computer must be running the app | The history is this computer's own store: with the app closed, or the switch off, there is nothing to list, read or continue. The list is fetched when you open it and when you refresh — it does not ride every chat change. |
| Continuing counts against the live-chat limit | Opening a stored session takes one of the computer's 6 live chats, the same limit the desktop has. When all 6 are busy the phone refuses and says why — **Your computer has 6 busy chats. Try again when one finishes.** — and the text you typed stays in the composer. (Behind that sentence the app answers the one line it always answers for the cap, *your computer has no room for another chat right now*; the phone words its own refusal from it, in your language, and never shows a server line.) |
| A session already open | If the app already holds that session open, continuing starts nothing: the phone goes to the chat that is already there. A session the app has open is never listed twice — it is a card in the inbox. |
| A session that is gone | A session you deleted on the computer answers **That session is no longer on your computer**, with **Back to the history** as the way out. |
| A very long session | Read backwards in pages from the end of its file, so there is no size cap: a session of any length is read in parts on the phone. Only a file the app cannot read at all draws **This cannot be previewed here** with **Load full chat**, which opens the session on the computer. |

## Security model

| Layer | What it means |
| --- | --- |
| Loopback only | The server binds `127.0.0.1` and `[::1]` on one fixed port and never `0.0.0.0`: nothing outside this computer can reach it directly. |
| Off by default | The server exists only while the switch is on. Turning the switch off closes the port immediately. |
| Serve is the bridge | `tailscale serve` proxies that loopback port onto your tailnet. **Never use `tailscale funnel` for this**: funnel publishes the same port to the whole internet. |
| Peer | A request must arrive from loopback, which only Serve does. |
| Host | `Host` must be a loopback name or this machine's MagicDNS name. |
| Owner | `Tailscale-User-Login` must equal the tailnet owner read from `tailscale status`: every device on your tailnet is admitted only under **your own login**. |
| Secret path | The serve entry proxies to the 64-hex secret path, compared in constant time. The address you open does not carry it: Tailscale adds the path to every request. Without it everything is a bare 404. |
| What can change something | Every action is a bounded, strict-JSON POST that must carry same-origin evidence; page loads are never gated that way. No CORS, no generic intent, no command in a body. **Continue** carries only the opaque id of a stored session, **New chat** only an opaque workspace id and the first message, **Close chat** only a chat id and the confirm flag, and **Review mode** only a chat id, a boolean and one of the two scope names (`clone` or `global`), **Profile** routes only a chat id, a profile name and one of the two apply mode names (`session` or `default`) — the profile confirmation token stays Rust-side and travels in no request, response or snapshot, **Adopt workspace** only an opaque workspace id (or nothing for the home folder) and a relative subpath, and **Diagram** only D2 source text (at most 8,000 characters, no control byte other than newlines/CR/tabs) and one of the two theme names (`light` or `dark`) — the computer renders it through the located D2 CLI off the thread with fixed arguments, source on stdin, local-file reads disabled, a bounded deadline/output and a small cache, and the answer is only the SVG or one fixed refusal with no path, stderr or OS error and no CSP change. The settings actions carry only safe preference values, one safe schema-1 settings document or a push flag/device id/test request; the settings view and export carry no absolute path, config folder, secret prefix, phone access state or credential/key, and the phone can never change phone access or rotate the prefix, install updates/packages or install D2. The history's list and read, the known-workspaces list, the files tree/file reads, the folders listing, the workspace code search and the settings view/export are GETs that start nothing. |

**The secret lives in Tailscale's configuration, not in the address.** The 64-hex path is what your serve entry proxies to, and Tailscale adds it to every request, so nobody types it and the address you open is not a secret. Two different gates do the work: the **owner login** keeps every other device on your tailnet out, because a request is admitted only under your own Tailscale account, and the **secret path** keeps every other program on this computer away from the loopback port. If the secret ever leaks (from this computer's serve configuration or from the app's data folder), press **Change the secret key** in Settings > Phone: the old serve entry stops matching at once, the setup steps come back, and running the new line publishes the new secret. The address on the phone stays the same root it always was.

Residual risks, stated plainly:

- **A program running as you on this computer can already act as you.** It can read the secret file and forge the identity header. Phone access adds no privilege such a program did not already have; it is not a defence against malware on the computer.
- **A tampered `tailscale` binary.** The app reads its facts from `tailscale status`, so a replaced binary could lie about the machine name and the owner account. The secret path stays the guard.
- **The app never drives Tailscale.** The serve entry you created belongs to Tailscale and outlives the app until you remove it.

## Turning it off

| What you want | How |
| --- | --- |
| Stop the server now | Switch **Allow access from the phone** off. The port closes immediately and the phone's address stops answering. |
| Take the bridge off your tailnet | In a terminal: `tailscale serve --https=443 off` (the line the section prints), or `tailscale serve reset` to clear every serve entry. |

## Troubleshooting

| What you see | Why | What to do |
| --- | --- | --- |
| **We could not find Tailscale on this computer.** | Tailscale is not installed, or not on the app's `PATH`; meanwhile the server refuses every request. | Install Tailscale, sign in, then press **Check again**. |
| **The server could not start.** with a reason naming `127.0.0.1:<port>` | Another program holds the port. The app never falls back to a wildcard. | Close the program holding the port, or turn the switch off and on again. |
| **Reconnecting…** on the phone | The stream closed: the phone left the tailnet, the computer slept, or the app was closed. What last arrived stays on screen. | Check the Tailscale app on the phone is connected and on the same tailnet. The phone retries with a growing wait, and immediately when the network returns or the page comes back to the front; the dot is green only while live. |
| **Sin señal de la computadora hace 30 s · reconectando** on the phone | The open stream went silent for 30 s without any event or ping, so the page closed the dead connection and is reconnecting on its own. What last arrived stays on screen. | Wait for it to reconnect; if it stays up, check the Tailscale app on the phone is connected and the computer still has gentle-desk open. |
| The address stopped working after **Change the secret key** | The serve entry still names the old secret path, so the app no longer matches it and the setup steps come back. | Run the new line Settings shows (or `tailscale serve reset` first, then the new line). The address is the same root as before, so the home screen icon keeps working once the new line ran. |
| A 404 on `https://<machine>.<tailnet>.ts.net/<prefix>/` | The address to open is the root: the secret path belongs to Serve and is added to every request, so a path typed into the browser arrives doubled and names nothing. | Open `https://<machine>.<tailnet>.ts.net/` instead, with the trailing slash and no path. |
| Tailscale prints a link about enabling Serve/HTTPS | Serve and HTTPS are not enabled on your tailnet yet. | Open the link, accept, and run the line again. |
| The page opens but shows nothing | The shell came from the phone's own cache, so the page can open while nothing answers on the computer: the app is closed, or the switch is off. | Open the desktop app and turn the switch on. If the app is open with no chat, the inbox says **No chat is open on the computer**. |
| **Avisos** is not offered on the phone, only install steps | The app is open in the browser, not installed, or has no controlling service worker. | Install it on the home screen and open it from that icon; the install steps are the card's own guide. |
| Notifications stop arriving | The computer app is closed, has no internet access, or tray notifications were turned off on either side. | Open the desktop app with internet, check **Avisar al celular** is on, and **Activar avisos** on the phone. |
