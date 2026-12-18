# Chat: clickable file paths in replies

Paths the assistant names in a reply (documents it created or mentioned) open with the system's default application on click, without searching the disk.

## Specs

- S1: «otra cosa es complejo hacer que cuando crear un documento o nombras un documento en el chat pueda ser pulsado para abrirlo sin tener que buscarlo manualmente?» — inline code spans and markdown links that name a local file path become clickable in drawn replies. Example paths from the maintainer's screenshot: `postulaciones/pucesd/` (folder) and `postulaciones/pucesd/Formato hoja de vida PUCESD - Johan Joseph Gracia Yugcha.docx` (file, with spaces).
- S2: A click opens the resolved path with the system default application (files) or file manager (folders), relative to the foreground chat's working directory (`foreground_folder.path`); absolute paths are allowed too. The path must exist; a relative path that escapes the chat folder is refused. Code blocks and non-path inline code (commands, identifiers, URLs) are not made clickable.
- S3: Security: the web side forwards the raw path and the chat folder to a new Rust command `open_path`; Rust validates (no control characters, resolve + canonicalize, relative containment) and refuses before the system opener runs. Existing `open_link` rules for http/https links are unchanged.

## Tasks

- T1 (S2, S3) inline: Rust `path_link` policy + `open_path` command + registration + tests + bindings regenerated. Commit: -
- T2 (S1, S2) inline: markdown path detection in `markdown.ts`, link handling in `links.ts`, `bridge.ts` wrapper, `folder` prop threaded to Markdown, tests. Commit: -

## Log

- L1 (2026-12-18, maintainer, verbatim): «otra cosa es complejo hacer que cuando crear un documento o nombras un documento en el chat pueda ser pulsado para abrirlo sin tener que buscarlo manualmente?»
- L2 (2026-12-18, implementation): T1 `path_link` policy + `open_path` command (`path_commands.rs`) + `tests/path_open.rs` (7 tests) + regenerated bindings; T2 `filePathOf` + click handling in `links.ts`, `openPath` in `bridge.ts`, codespan path links in `markdown.ts`, `folder` prop threaded Thread→Message→AssistantMessage→Markdown, `file-links.test.ts` (8 tests). Verification: PASS by gentle-ai-verify (no blockers). Added regression probes for nested `..` traversal, folder control characters and DOM href injection after the review.
