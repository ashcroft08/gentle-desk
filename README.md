<a id="top"></a>

<div align="center">
  <img src="apps/desktop/src-tauri/icons/128x128.png" width="96" alt="Gentle Shell Desktop icon: a neon rose outline">
</div>

<h1 align="center">Gentle Shell Desktop</h1>

<p align="center"><em>Preview: under active development; features and behavior change between releases.</em></p>

<p align="center"><strong>Your gentle-shell coding agent, in a window of its own.</strong></p>

<p align="center">
  <a href="https://github.com/ashcroft08/gentle-desk/releases/latest"><img src="https://img.shields.io/github/v/release/ashcroft08/gentle-desk?style=for-the-badge&labelColor=1A1218&color=F095C8" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/ashcroft08/gentle-desk?style=for-the-badge&labelColor=1A1218&color=F095C8" alt="MIT license"></a>
  <a href="https://github.com/ashcroft08/gentle-desk/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/ashcroft08/gentle-desk/ci.yml?style=for-the-badge&labelColor=1A1218&color=F095C8" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-x64-F095C8?style=for-the-badge&labelColor=1A1218" alt="Windows x64">
  <img src="https://img.shields.io/badge/Tauri-2-D7A0B8?style=for-the-badge&labelColor=1A1218" alt="Tauri 2">
  <a href="https://github.com/ashcroft08/gentle-desk/stargazers"><img src="https://img.shields.io/github/stars/ashcroft08/gentle-desk?style=for-the-badge&labelColor=1A1218&color=F095C8" alt="GitHub stars"></a>
</p>

<p align="center">
  <strong>
    <a href="#download">Download</a>
    &nbsp;|&nbsp;
    <a href="#what-you-get">What you get</a>
    &nbsp;|&nbsp;
    <a href="#first-start-which-home">First start</a>
    &nbsp;|&nbsp;
    <a href="#for-developers">For developers</a>
  </strong>
</p>

<br>

<p align="center">
  <img width="100%" src="docs/assets/screenshots/chat.png" alt="Gentle Shell Desktop with a workspace tree on the left and a chat on the right: a question about a range parser, an answer with a short list of changes, a Rust code block and a message box at the bottom">
</p>

<p align="center">Your terminal can run an agent. A window can keep your workspaces and chats in sight while it works.<br><strong>Gentle Shell Desktop is a desktop app for <a href="https://github.com/Gentleman-Programming/gentle-shell">gentle-shell</a>, the coding agent built for pi.</strong></p>

It does not reimplement the agent: it starts `gentle-shell --mode rpc` for each chat and speaks pi's JSONL RPC. Your sessions, models and sign-ins stay where gentle-shell keeps them.

## Download

| Your computer | Download | Then |
| --- | --- | --- |
| **Windows 10 or 11 (x64)** | [Latest release](https://github.com/ashcroft08/gentle-desk/releases/latest) | Run `Gentle.Shell.Desktop_<version>_x64-setup.exe`. It installs for your user only, no administrator rights needed. |

> **Your computer may warn you the first time.** The installer is not code-signed yet, so Windows can show *Windows protected your PC*. Click **More info**, then **Run anyway**.

The installer ships portable Node LTS beside the app executable as the tool that installs and updates `gentle-shell`; no private gentle-pi copy is bundled. No Node or npm has to be installed on the machine: on first start `gentle-shell` is installed into the machine's global npm prefix, so the terminal and the app share the same installation, and a missing shell is repaired silently ([First start](#first-start)).

### Requirements

- **Windows 10 or 11, x64.**
- **No Node/npm prerequisite**: the installer bundles portable Node to install and update `gentle-shell` into the global npm prefix.
- **Windows Terminal**, for the buttons that open a shell. Without it those buttons still work: they open a plain console window instead.

## What you get

### Your workspaces and your chats, in one tree

<img width="100%" src="docs/assets/screenshots/chat-pink.png" alt="The same chat in the pink Gentleman-Cute theme: workspaces api-service, landing-page and notes, each with its own chats and how long ago they were touched">

- **Workspaces are folders.** Add one with the folder picker or create a new folder; every chat of that folder lives under it, and "New session" opens a chat in the folder you are in.
- **The list keeps itself up to date.** The app watches the sessions folder, so a chat started elsewhere shows up without a refresh. The sidebar only draws the rows on screen and was measured against a home of 50,000 sessions (see [`odd/tasks/t9-measurements.md`](odd/tasks/t9-measurements.md)).
- **Chats that need you say so.** A chat that is working, has a new reply, or is waiting for you shows a mark in the tree, and warnings and errors stay on screen until you dismiss them.
- **Rename a chat from the list.** The row's "..." menu turns its title into an input: Enter saves the name and Escape cancels. The name is written the way pi writes it, as a `session_info` line in that chat's own session file, so the terminal shows the same title. A chat that is running a turn cannot be renamed until it ends, and an empty name is refused with a line under the tree.
- **Delete a chat from the list.** The same menu asks first, in a dialog that names that chat's real session file; Delete then removes that one file, and nothing else in the folder. A chat that is running a turn asks you to stop it first. A folder that only your history knew about leaves the tree with its last chat.
- **Six themes**: system, dark and light, plus the three gentle-shell ones (Gentle, Gentleman-Cute and Gentleman-Sexy). The window's own title bar follows the one you pick.

### Images, by drag and drop

Drag saved image files (png, jpg, jpeg, webp, gif; up to 8 and 64 MB per message) onto the message box. Each one shows a thumbnail you can remove before sending, the sent message keeps the thumbnails, and the model receives the picture itself, not only its path. A screenshot that is only on the clipboard cannot be pasted: save it as a file first, like in the terminal.

### Settings, in ten sections

The gear at the bottom of the sidebar opens Settings: **General** (what this app needs on the machine), **Appearance** (the theme), **Updates**, **Account**, **Usage** (the subscription numbers), **Language** (the app's own words), **Notifications** (a tone and a system notification while the window is not in front), **Phone** (your chats and agents live from the phone, over Tailscale) and **About** (the name and the version this run runs as). The arrow keys walk the rail.

**Profiles are not a section.** They live in each chat's own Profile tab: a settings section made them look global, and a profile is what that chat runs. The tab names the profile the chat uses, and edits the used profile's orchestration mode, its fallback chains and the pin of the chat's worktree; it also applies the profile, here or as the default for new chats. Creating a profile and adding agents are still the shell's (`/gentle:profiles`), and the tab's one button opens it there.

<img width="100%" src="docs/assets/screenshots/settings-account.png" alt="The Account section of the Settings dialog: one row naming the provider commandcode, tagged Signed in (not checkable), with Open shell to sign in or out and Check again buttons under it">

**Account** names each provider the shell is signed in to and what the check said about it (Connected, Signed in (not checkable), Not ready). It shows names only, never a credential, and its button opens the shell to sign in or out.

<img width="100%" src="docs/assets/screenshots/settings-updates.png" alt="The Updates section of the Settings dialog: a card tagged Everything is up to date, the line This app 0.1.12, pi 1.5.2 and shell 4.7.0, and a Check again button">

**Updates** checks once when the app opens and again only when you ask it to. It compares pi against the npm registry and shows the versions this machine runs; when something is behind, Update runs the shell's own update in a terminal window and stays dead until every chat is closed.

The buttons that open a shell - Edit in terminal in the chat's Profile tab, Open shell to sign in or out, Update - use **Windows Terminal** when it is installed.

### How full the chat is

<img width="100%" src="docs/assets/screenshots/context-chip.png" alt="A chat open with the workspace tree on the left and the conversation on the right, the composer at the bottom: the message box, the keys hint, and a context chip reading 6% beside the model DeepSeek V4.1 Flash (latest) and the thinking level high">

The composer shows how much of the model's window the chat is using, as a percentage beside the model pills, with the token count on hover. It takes the warning tone from 75% and the danger tone from 95%, and a chat that just compacted shows a dash instead of a number.

### The rest of the conversation

- **Helpers** have their own tab: one card per helper with its state, and each helper's thread.
- **Questions from the agent** (confirm, choose, type, edit) open as a dialog over the chat.
- **Stop** with the button or with `Esc`. **Copy** on every reply. Links open in your browser.
- **A readable width.** The conversation stays about 75 characters per line, so a big window does not turn it into a very long line.
- **An orderly close.** Closing the window stops every chat process, saves the session list and your settings, and leaves nothing running behind.

**Your phone, too.** Settings > Phone, switched on, publishes this app to your own Tailscale network while it is open: the install, the one `tailscale serve` line and the limits are in [`docs/phone-access.md`](docs/phone-access.md).

## First start

<table>
  <tr>
    <td width="50%"><img src="docs/assets/screenshots/missing-shell.png" alt="Screen shown when gentle-shell is not installed: it names the command npm install -g gentle-pi and offers Install gentle-shell and Check again"></td>
  </tr>
</table>

The app runs the machine's global `gentle-shell`, resolved in this order: `GENTLE_SHELL_BIN` when it is set, then the folders of `PATH`, then the npm global folder (`%APPDATA%\npm` on Windows). The installer bundles portable Node LTS next to the app executable (`runtime/shell/node`, populated at build/release time; `GENTLE_DESK_BUNDLED_RUNTIME` overrides it for development) only as the tool that installs and updates that global copy.

- **`gentle-shell` already installed:** the app opens directly and installs nothing.
- **No `gentle-shell` found:** the repair screen appears and starts the install **by itself, without asking** (using the bundled Node/npm when present, or the host npm fallback). It installs `gentle-pi` into the machine's global npm prefix (`%APPDATA%\npm` on Windows), copies `node.exe` beside the shims and adds the npm global folder to the user `PATH`, so a normal terminal can run `gentle-shell` too. It shows honest progress, the failure output and a retry button, plus Check again. No screen asks about pi or a separate home.
- **`gentle-shell` resolved:** the app opens directly. gentle-shell always runs on its own isolated home at `~/.gentle-shell/agent` (or `GENTLE_SHELL_HOME` when set); any `~/.pi/agent` folder on the machine is left untouched. Its children, including `gentle-shell upgrade`/`update`, get `npm_config_prefix` set to the global prefix and the bundled Node/npm on `PATH`, so in-app updates work on a machine with no system Node.

<p align="right"><a href="#top">Back to top</a></p>

## For developers

Progress and decisions live in [`odd/tasks/`](odd/tasks/).

### Layout

```
crates/gentle-core   UI-free core: RPC protocol, codec, chat state (pure, testable)
crates/backend       Launcher resolution (global gentle-shell + npm .cmd shims, bundled Node env) and the rpc child process (no orphans)
crates/app           Application state, reducers and commands (no window framework)
crates/runtime       UI-agnostic runtime: chat children, session refresh, startup,
                     app config, workspaces
apps/desktop         The Tauri 2 app: src-tauri (Rust bridge, commands, events) and
                     src (Svelte view, one component per file)
crates/term          gentle-term: terminal client, prompt -> streamed reply
```

Layers, with dependencies in one direction only:
`apps/desktop` (Tauri bridge and Svelte view) -> `runtime` (chat children, session refresh, startup; no window framework) -> `app` (state, reducers, commands) -> `backend` (process spawner, session index, config) -> `gentle-core` (RPC protocol).

### Development

Requires Rust stable and, on Windows, the MSVC Build Tools.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Dev builds carry line tables only, so backtraces still name `file:line` while `target/` stays small.
Use `cargo build --profile debugging` when a debugger needs full variables and types.

The web side lives in `apps/desktop` (Node and npm required):

```sh
cd apps/desktop
npm ci
npm run lint && npm run check && npm run test
npm run build   # the Rust app embeds the built dist/
```

To build the Windows installer (NSIS, per-user, no admin rights needed), prepare the bundled Node runtime first (it downloads the pinned Node LTS win-x64 archive and checks its sha256 under `apps/desktop/src-tauri/runtime/shell/node/`):

```sh
node tools/runtime/prepare.mjs   # --dry-run prints the pinned plan and writes nothing
cd apps/desktop
npx tauri build   # writes target/release/bundle/nsis/Gentle Shell Desktop_<version>_x64-setup.exe
```

`tauri.conf.json` ships `runtime/shell/node/` through `bundle.resources`, so NSIS installs it beside the executable (see `apps/desktop/src-tauri/runtime/README.md`). CI builds with `tauri build --no-bundle` use the committed placeholders (`runtime/shell/.keep` and `runtime/shell/node/.keep`, so `bundle.resources` validates on a clean checkout) and resolve the machine's `GENTLE_SHELL_BIN`/`PATH` for development.

The installer shows the rose on its welcome and header pages: `tools/installer/make-images.ps1` draws
`apps/desktop/src-tauri/installer/sidebar.bmp` and `header.bmp` from the app icon (run it again after changing the icon).
The icon set under `apps/desktop/src-tauri/icons/` is generated from `apps/desktop/app-icon.png`
with `npx tauri icon app-icon.png -o src-tauri/icons`.

To run the app against the stand-in shell instead of a real gentle-shell, set
`GENTLE_SHELL_BIN` to `tools/fake-gentle-shell/fake.mjs`. It wins over both the
`PATH` folders and the npm global folder; the bundled Node, when present, only
supplies `node`/`npm` to its children.

The fixtures under `crates/gentle-core/tests/fixtures/` are recorded RPC streams copied from the reference TypeScript app (`gentle-shell-desktop`).

### Code organization

One responsibility per file; no file that collects everything. Rules of thumb:

- A file that grows past roughly 150-200 lines, or starts mixing concerns (state, wiring, drawing, I/O), is split before the next feature lands in it.
- UI (`apps/desktop/src/`): one Svelte component per file (eslint `max-lines` 200 enforces it). Rust owns the state; the web side is a pure view over the pushed state and sends intents back. New UI is a new component file.
- Logic that can be pure goes in `gentle-core` or `gentle-app` (testable without a window or a process); I/O stays in `gentle-backend`.
- Runtime logic (chat children, session refresh, startup) lives in `gentle-runtime`, with no window-framework imports; `apps/desktop/src-tauri` keeps only the Tauri wiring.
- Tests sit next to the code (`foo/tests.rs` or `tests/`), and a refactor keeps them green unchanged.

## License

MIT, see [LICENSE](LICENSE). The copyright line names the chain this app stands on, and [NOTICE.md](NOTICE.md) says what each part is: pi, gentle-shell and gentle-shell-desktop, and this app.

<br>

<div align="center">

<a href="https://github.com/Gentleman-Programming/gentle-ai"><img src="https://raw.githubusercontent.com/Gentleman-Programming/gentle-ai/main/docs/assets/brand/built-with-gentle-ai.png" alt="Built with Gentle-AI" width="240"></a>

</div>
