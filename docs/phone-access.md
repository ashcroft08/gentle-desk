# Your chats and agents, live, on your phone

Gentle Desk can open a small server on this computer, for as long as the app is open, so your phone — already on your own Tailscale network — shows your chats and their agents live, and lets you act on them: send a message, stop a run, answer a question. Nothing goes through anyone's cloud: the app is the server, `tailscale serve` is the only bridge, and the bridge lives inside your tailnet. Two limits come first: **it works only while the desktop app is open on this computer**, and **the phone must be on the same tailnet, signed in with the same account**.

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
- [ ] It says **Published on your network. Open it on the phone:**, and the steps fold under **See how it was set up** — they return only when the access stops matching, for example after you change the secret address.
- [ ] The phone shows a green **Live** dot and your chats, grouped.

> The section's **See the guide** link opens this page.

## What you can do from the phone

### Watch: four screens

| Screen | What it shows |
| --- | --- |
| **Chats** (the inbox) | Every chat the app has open, in four cards: **Needs you**, **Working**, **New reply**, **Open**. A chat with nothing happening is marked **Quiet**. |
| A chat | Its live thread, the context line (workspace · model) under the title, a **↓ N new** pill when rows arrived below the fold, and the **Chat \| Agents** selector. |
| A chat's agents | Its agents under **Running** and **Finished**. |
| An agent's thread | **What it was asked**, then that agent's own rows. |

The arrow at the top goes up one level: agent's thread, its chat's agents, that chat, the inbox.

### Act: three actions

| Action | How it works |
| --- | --- |
| **Send** | Type in the composer and press **Send**. It reaches that chat as if you had typed it on the computer; the desktop does not switch chats because the phone acted. |
| **Stop** | The button asks first — **Stop the run?** with **Stop**, **Keep working** and **Cancel**. Stopping ends what the agent is doing; what it already did stays. |
| **Answer** | When the agent asks, the question takes the composer's place: one question at a time, in the shape it came in (confirm, choose, type or edit). Answer, or **Edit** a free-text one first. |

### What you cannot do

- **Nothing else on the computer.** No settings, no profiles, no files, no terminal, no new chat, no model change: three actions exist, and no other request is reachable.
- **No queue of its own.** While a chat is working, the composer is **Stop**, the text stays editable, and **Send** comes back when the turn ends — the same as on the desktop.
- **No notifications in this release.** The phone shows what is live while you look at it; it does not ring you when an agent needs you.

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
| What can change something | Every action is a bounded, strict-JSON POST that must carry same-origin evidence; page loads are never gated that way. No CORS, no generic intent, no command in a body. |

**The secret lives in Tailscale's configuration, not in the address.** The 64-hex path is what your serve entry proxies to, and Tailscale adds it to every request, so nobody types it and the address you open is not a secret. Two different gates do the work: the **owner login** keeps every other device on your tailnet out, because a request is admitted only under your own Tailscale account, and the **secret path** keeps every other program on this computer away from the loopback port. If the secret ever leaks (from this computer's serve configuration or from the app's data folder), press **Change the secret address** in Settings > Phone: the old serve entry stops matching at once, the setup steps come back, and running the new line publishes the new secret. The address on the phone stays the same root it always was.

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
| The address stopped working after **Change the secret address** | The serve entry still names the old secret path, so the app no longer matches it and the setup steps come back. | Run the new line Settings shows (or `tailscale serve reset` first, then the new line). The address is the same root as before, so the home screen icon keeps working once the new line ran. |
| A 404 on `https://<machine>.<tailnet>.ts.net/<prefix>/` | The address to open is the root: the secret path belongs to Serve and is added to every request, so a path typed into the browser arrives doubled and names nothing. | Open `https://<machine>.<tailnet>.ts.net/` instead, with the trailing slash and no path. |
| Tailscale prints a link about enabling Serve/HTTPS | Serve and HTTPS are not enabled on your tailnet yet. | Open the link, accept, and run the line again. |
| The page opens but shows nothing | The shell came from the phone's own cache, so the page can open while nothing answers on the computer: the app is closed, or the switch is off. | Open the desktop app and turn the switch on. If the app is open with no chat, the inbox says **No chat is open on the computer**. |
