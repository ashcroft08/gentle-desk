# workspace-file-links: only existing workspace files become clickable links

In drawn markdown (chat replies, file previews, helpers, Engram, what's-new),
path-like inline code and local markdown links currently become clickable links
purely syntactically. That makes release-note code like `notifications.json`
and absolute paths outside the open project (for example a PDF in the user's
home folder) look clickable, and clicking an outside path leaves the app.

Fix: a local file reference becomes a link only when it resolves to an existing
file in the current workspace folder AND the view can open files in the lateral
drawer; clicking it opens that drawer. Everything else stays plain text/code.
External http/https links stay links via open_link.

## Specs

- S1: "porque sale asi yo una vez quise que los archivos se puedan abrir y por eso creo que sale asi, arregla eso ahora hagamos que solo los archivos que existe en el proyecto que yo abra aparezcan asi y si le doy clic que se abra en la parte lateral ya que ya podemos hacer eso y con eso lo que hice hacer es que el usuario se mantenga en la app"

## Tasks

- T1: Workspace file index (workspaceTree per folder, cached/cleared for tests) and pure file-link availability/filter helpers.
- T2: Markdown rendering (Markdown.svelte) filters local file links against the workspace index and opener; links.ts opens only workspace files in the lateral drawer (no open_path fallback); what's-new / no-folder contexts strip local file links.
- T3: Tests: existing path-link behavior updated, new regressions for outside-workspace path (chat PDF case), no-folder what's-new `notifications.json` case, workspace file click opening drawer, external links still open_link; check/lint/full suite/build.
- T4: Verify, commit, PR, merge and push.

## Log

- L1: "porque sale asi yo una vez quise que los archivos se puedan abrir y por eso creo que sale asi, arregla eso ahora hagamos que solo los archivos que existe en el proyecto que yo abra aparezcan asi y si le doy clic que se abra en la parte lateral ya que ya podemos hacer eso y con eso lo que hice hacer es que el usuario se mantenga en la app"
- L2 (evidence, 2026-12-20, worker+parent): new `thread/workspace-files.ts` (workspaceTree index with TTL cache + clearWorkspaceFileIndex + workspaceFileOf), `thread/file-links.ts` (pure filterFileLinks unwrapping local anchors not in the workspace set / without folder+opener), `links.ts` no open_path fallback (workspace files open via openFile only; http/https via openLink), `Markdown.svelte` loads the index reactively per folder and filters splitMarkdown parts (skips DOM parse without `<a `), `markdown.ts` renders absolute Windows hrefs via safeMarkdownHref so DOMPurify keeps them only for validated workspace anchors. Regressions: outside absolute PDF (Image #2), no-folder What's-new `notifications.json` (Image #1), workspace file link opens drawer via openFile, http links still openLink; dirty full suite 337 files passed, build OK, check/lint clean, focused 106 passed. Working app HMR updated.
