---
title: Runbook — Turn on and troubleshoot phone access
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/mod.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/prefix.rs
  - apps/desktop/src-tauri/src/phone/service.rs
  - apps/desktop/src-tauri/src/phone/tailnet.rs
  - apps/desktop/src-tauri/src/phone/serve.rs
  - apps/desktop/src/settings/PhonePane.svelte
  - apps/desktop/src/settings/phone-copy.ts
  - crates/runtime/src/app_config/config.rs
verified: fc4e8d5
status: current
---

# Runbook — Turn on and troubleshoot phone access

The complete user guide is [docs/phone-access.md](../../phone-access.md); this runbook is the short operational procedure and troubleshooting checklist. Two limits apply first: the desktop app must be open on the computer and the phone must be signed into the same Tailscale tailnet account (`docs/phone-access.md`).

## Turn it on

1. **Install Tailscale** on both the computer and the phone and sign in with the same account.
2. **Open Settings > Phone** in gentle-desk and switch on **Allow access from the phone** (Spanish: **Celular** → **Permitir el acceso desde el celular**). The app writes `phone_access: true` to `config.json` and starts the loopback server on `127.0.0.1:47480` (and `[::1]:47480` when available) in the same answer. When off (the default) no port is open (`apps/desktop/src-tauri/src/bridge/phone.rs`; `phone/server.rs`).
3. **Publish it once.** The section shows the exact line for this machine, with Copy:
   ```text
   tailscale serve --bg http://127.0.0.1:<port>/<prefix>
   ```
   Run it in a terminal. First time, Tailscale may print a link to enable Serve/HTTPS — open it, accept, and run the line again; if it refuses, use an elevated terminal (`docs/phone-access.md` "Quick path").
4. **Open it on the phone** at the root address the section shows:
   ```text
   https://<machine>.<tailnet>.ts.net/
   ```
   Do not append the prefix/path: `tailscale serve` adds the secret path to every request; a path typed by hand arrives doubled and answers 404. Add it to the home screen for full-screen PWA use.

Done when:

- Settings > Phone says **Tailscale ready · \<machine> · owner account verified**.
- It says **Published on your network. Open it on the phone:** and the setup steps fold under **See how it was set up**.
- The phone shows a green **Live** dot and the chats grouped in the inbox.

## What the desktop writes and where

- `config.json`: `phone_access` (and `phone_push` for notifications) under `<roaming app data>/gentle-desk/` (`%APPDATA%` on Windows; `$XDG_CONFIG_HOME` else `$HOME/.config` on Linux).
- `<roaming app data>/gentle-desk/phone/prefix`: the 64-hex secret path, generated once from the OS CSPRNG and reused across restarts; rotating it changes the serve line and invalidates the old serve entry (`phone/prefix.rs`). On Linux the phone state folder follows the XDG data root (`$XDG_DATA_HOME` else `$HOME/.local/share`; `crates/backend/src/dirs.rs`).
- `phone/vapid-key` and `phone/push-subscriptions.json` exist only when Web Push is enabled (`phone/push/mod.rs`).
- `phone/attachments/` is created on the first accepted document (≤ 32 files, ≤ 200 MiB, 7-day retention).

## Optional: phone notifications (Web Push)

1. Install the PWA to the home screen and open it from the icon; tap **Activar avisos** (Turn on notifications) and accept the browser prompt.
2. In Settings > Phone, switch on **Notify the phone** (Avisar al celular); the card lists subscribed devices and offers **Send a test notification**.
3. The computer signs with its own VAPID key and encrypts the push; for three moments (needs you / question pending / done), the payload carries kind, chat id, bounded chat title, optional workspace label and optional bounded pending-dialog line — never the transcript or model output.
4. Turn off per device with **Remove**, switch off **Notify the phone**, or change the secret key (which deletes every subscription and the push key) (`docs/phone-access.md` "Notifications"; `phone/push/mod.rs`).

## Troubleshooting

| Symptom | Cause | Fix |
| --- | --- | --- |
| **We could not find Tailscale on this computer.** | Tailscale is not installed or not on the app's `PATH`; the server refuses every request. | Install Tailscale, sign in, press **Check again**. |
| **The server could not start.** naming `127.0.0.1:<port>` | Another program holds the port. The app never falls back to a wildcard. | Close the program holding the port, or toggle the switch off and on. |
| **Reconnecting…** on the phone | Stream closed: phone left the tailnet, computer slept, or app closed. | Check Tailscale on both devices; the phone retries with backoff and when the network/page returns. |
| **Sin señal de la computadora hace 30 s · reconectando** | Stream silent for 30 s; page closed the connection and is reconnecting. | Wait for reconnect; check Tailscale and that the app is open. |
| Address stops working after **Change the secret key** | Serve entry still names the old prefix. | Run the new line Settings shows (or `tailscale serve reset` first). The phone's root address stays the same. |
| 404 on `https://<machine>.<tailnet>.ts.net/<prefix>/` | Prefix typed in the browser; Serve already adds it. | Open the root with trailing slash and no path. |
| Tailscale prints a link about enabling Serve/HTTPS | Serve/HTTPS not enabled on the tailnet yet. | Open the link, accept, run the line again. |
| Page opens but shows nothing | Service-worker cached shell opened while the computer app is closed or the switch is off. | Open the desktop app and turn the switch on. |
| **Avisos** only shows install steps | App opened in a browser, not installed, or no controlling service worker. | Install to the home screen and open from the icon. |
| Notifications stop | Computer app closed, no internet, or notifications off on either side. | Open the app with internet; check **Avisar al celular** and **Activar avisos**. |
| Phone says your computer has no room for another chat | Live-chat cap (6) is full with busy chats. | Close/finish a chat on the computer and retry; phone text stays in the composer. |

## Turn it off or change the secret

| Goal | Action |
| --- | --- |
| Stop the server now | Switch **Allow access from the phone** off; the port closes immediately and the address stops answering. |
| Remove the tailnet bridge | In a terminal: `tailscale serve --https=443 off` (the line Settings prints), or `tailscale serve reset` to clear every serve entry. The app never drives Tailscale and the serve entry belongs to Tailscale until removed. |
| Rotate the secret | Settings > Phone → **Change the secret key**; then run the new serve line. |
| Check state | Settings > Phone reads `tailscale status --json` and `tailscale serve status --json` (3 s budget each); a failed start is shown as one notice line. |

## Security reminders

- Use `tailscale serve`, **never** `tailscale funnel` (funnel publishes the port to the internet).
- The server binds loopback only; the owner login check and the secret path both must pass; the phone never receives the secret, absolute paths or configuration folder (`apps/desktop/src-tauri/src/phone/mod.rs`; [auth.md](../../security/auth.md)).
- Residual risks: a same-user local program can read the secret file and forge the identity header; a tampered `tailscale` binary can lie (`docs/phone-access.md`).

## Open questions

- Should the runbook include a one-command health check from the desktop (for example an internal `api/ping` copy button)? TBD (owner: maintainer); Settings currently shows `Tailscale ready`, published state and the live address, and the PWA shows the Live dot.
