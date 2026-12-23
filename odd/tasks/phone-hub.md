# Phone hub: one phone app for any number of machines

Today every machine with the desktop app open serves its own PWA from its own tailnet origin with its own secret prefix, VAPID key and push subscriptions; two laptops are two installed phone apps that know nothing of each other. The hub makes the phone install ONE app and reach every paired machine from it.

## Specs

S1: "actualmente lo del celular si tengo instalado en 2 laptops o mas me sirve dos apps diferentes, como podriamos hacer para que la app sirviera las dos maquinas o las maquinas que sea" — one installed phone app reaches N paired machines, any number, through one origin and one secret prefix.

S2: "Quiero la opcion mas optima y completa" — the hub/aggregator architecture (ADR 0006): one hub machine serves the PWA, the secret prefix, the VAPID key and the push subscriptions; every agent machine keeps its local server and is reached from the hub over the tailnet with a per-machine pairing token.

S3: Security invariants of ADR 0004 stay: the phone talks only to the hub's closed allowlist; agents accept hub calls only with their paired token; no absolute path, prefix or credential ever travels to the phone; a machine that is off or unreachable answers a typed refusal and does nothing else; push stays off unless the user turned it on.

S4: The single-machine phone access (no hub, no paired machines) behaves byte-identically to today.

## Tasks

T1 (S2) `crates/hub`: pure hub core — machine registry (opaque id, display name, tailnet base url, pairing token, last seen), pairing code create/consume, route resolution `api/m/<id>/...` -> machine + agent path, merged-machine list model, typed refusals. No HTTP, no filesystem.
T2 (S2, S3) Agent endpoint: the machine-to-machine surface a hub calls on an agent (authenticated with the machine's pairing token, same closed allowlist as the phone, no desktop-only route). Loopback + tailscale serve path, token gate, tests.
T3 (S1, S2, S3) Hub phone server: hub's existing phone server serves the PWA once; new routes `GET api/machines` and `api/m/<id>/...` proxying to agents with bounded deadlines and typed 503/504; hub aggregates the phone's views (sessions, workspaces) across machines and routes actions to the selected machine; S4 fallback when no machine is paired.
T4 (S3) Push: the hub owns the single VAPID key pair and subscriptions; agents report done moments to the hub; hub sends one push naming the machine; nothing is sent while push is off.
T5 (S1) UI: PWA machine switcher (chip in the header, persisted per device, machine-scoped actions); desktop Settings › Phone on the hub lists paired machines with pairing and unpair; on an agent it shows "connected to hub <name>".
T6 (S3) Docs: ADR 0006 stays current, docs/features/phone/ gains the hub flow/data/states, threat model and glossary updated, docs gate green.

## Log

L1: "actualmente lo del celular si tengo instalado en 2 laptops o mas me sirve dos apps diferentes, como podriamos hacer para que la app sirviera las dos maquinas o las maquinas que sea"
L2: "hazlo" (in reply to: delete release v0.27.0 — unrelated, recorded for history only)
L3: "Quiero la opcion mas optima y completa" (choosing the hub architecture over the cosmetic short fix and the multi-backend PWA)
L4: the maintainer asked not to store memory in Engram ("No guardes en engram"), so this feature has no Engram mirror.
