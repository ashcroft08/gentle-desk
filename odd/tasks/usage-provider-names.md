# Usage cards: friendly provider names instead of raw source ids

Branch: `fix/usage-modal-cleanup` worktree (from `origin/main` 7c99e4d, 0.15.0). Desktop web.

## Specs

- **S1 (verbatim):** "antes se mostraba un texto de claude, gemini y command code, se puede eliminar o no mostrar el texto que tiene y dejar esos para una mejor presentacion" — screenshot of the Usage modal showing raw provider ids "antigravity", "commandcode", "claude-bridge" as card headings.
  The Usage provider cards draw friendly names instead of the raw source ids: `antigravity` → Gemini, `commandcode` → Command Code, `claude-bridge` → Claude (the names of the approved design). Any other id stays exactly as the source sent it. The mapping is presentation-only: the raw id remains the row identity/key and the card keeps its limit-reached/plan labels, bars and percentages as they are. Same brand names in EN and ES.

## Tasks

- T1 — S1 — Presentation map in usage.ts/usage-copy.ts, UsagePane heading uses it, tests (known ids + fallback + keys untouched), design docs if a provider-name rule is documented — route: worker — commit:

## Log

- L1 (verbatim): "antes se mostraba un texto de claude, gemini y command code, se puede eliminar o no mostrar el texto que tiene y dejar esos para una mejor presentacion" + screenshot of the Usage modal (antigravity / commandcode / claude-bridge).
- L2 (evidence): UsagePane.svelte draws `<h4>{provider.provider}</h4>`; usage.ts `providerRow` carries the raw `provider` string; usage-copy.ts comment says provider names were passed through ("What does NOT move: the provider names..."); the shell's usage sources report ids antigravity, commandcode, claude-bridge (no friendly labels in gentle-pi 5.4.0 usage sources).
