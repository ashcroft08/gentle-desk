<script lang="ts">
  // The office document preview in the file drawer (office-preview T3): DOCX,
  // XLSX and PPTX are fetched from the tokenized gentle-media URL and parsed
  // locally from their ZIP+XML parts. Loading, parse failures and capped
  // documents say so; the open-with-system-app action is always available.
  import { untrack } from 'svelte'
  import type { WorkspaceMediaView } from '../contract/bindings'
  import { openPath } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import { officeKind } from './file-modes'
  import { loadOfficeDocument, type OfficeDocumentData } from './office-load'
  import { treeCopy } from './tree-copy'

  let {
    path,
    folder,
    media,
    mediaError,
  }: {
    path: string
    folder: string
    media: WorkspaceMediaView | null
    mediaError: string | null
  } = $props()

  const copy = $derived(treeCopy(language.current))
  const kind = $derived(officeKind(path))

  type State =
    | { status: 'loading' }
    | { status: 'error'; reason: string }
    | { status: 'ready'; doc: OfficeDocumentData }
  let state = $state<State>({ status: 'loading' })
  let seq = 0

  $effect(() => {
    const url = media?.url ?? null
    const mimeKind = kind
    const failure = mediaError
    const token = untrack(() => {
      seq += 1
      return seq
    })
    if (failure !== null) {
      state = { status: 'error', reason: failure }
      return
    }
    if (url === null || mimeKind === null) {
      state = { status: 'loading' }
      return
    }
    state = { status: 'loading' }
    void loadOfficeDocument(url, mimeKind)
      .then((doc) => {
        if (token === seq) state = { status: 'ready', doc }
      })
      .catch((error: unknown) => {
        if (token !== seq) return
        state = {
          status: 'error',
          reason: error instanceof Error ? error.message : String(error),
        }
      })
  })
</script>

<div class="of-body">
  <div class="of-actions">
    <button type="button" class="btn of-open-btn" onclick={() => void openPath(path, folder)}>
      {copy.openExternally}
    </button>
  </div>
  {#if state.status === 'loading'}
    <p class="fd-fileState" role="status">{copy.officeLoading}</p>
  {:else if state.status === 'error'}
    <p class="fd-fileState err" role="alert">
      {copy.officeFailed}<span class="fd-reason">{state.reason}</span>
    </p>
  {:else if state.doc.kind === 'docx'}
    <div class="fd-scroll">
      <div class="fd-doc">
        <!-- sanitized document HTML from office-docx.ts (escaped + sanitizeDocumentHtml) -->
        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
        <div class="md">{@html state.doc.html}</div>
      </div>
    </div>
  {:else if state.doc.kind === 'xlsx'}
    <div class="fd-scroll">
      <div class="of-sheets">
        {#if state.doc.workbook.truncated}
          <p class="fd-note" role="status">{copy.officeTruncated}</p>
        {/if}
        {#each state.doc.workbook.sheets as sheet, sheetIndex (sheetIndex)}
          <section class="of-sheet">
            <h3 class="of-sheet-name">{sheet.name}</h3>
            {#if sheet.rows.length === 0}
              <p class="of-empty">{copy.officeEmpty}</p>
            {:else}
              <div class="of-table-wrap">
                <table class="of-table">
                  <tbody>
                    {#each sheet.rows as row, rowIndex (rowIndex)}
                      <tr>
                        {#each row as cell, cellIndex (cellIndex)}
                          <td>{cell}</td>
                        {/each}
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
          </section>
        {/each}
      </div>
    </div>
  {:else}
    <div class="fd-scroll">
      <div class="of-slides">
        {#if state.doc.presentation.truncated}
          <p class="fd-note" role="status">{copy.officeTruncated}</p>
        {/if}
        {#if state.doc.presentation.slides.length === 0}
          <p class="of-empty">{copy.officeEmpty}</p>
        {/if}
        {#each state.doc.presentation.slides as slide, index (index)}
          <section class="of-slide">
            <span class="of-slide-no">{index + 1}</span>
            {#if slide.paragraphs.length === 0}
              <p class="of-empty">{copy.officeEmpty}</p>
            {:else}
              {#each slide.paragraphs as paragraph, pIndex (pIndex)}
                <p class={paragraph.title ? 'of-title' : ''}>{paragraph.text}</p>
              {/each}
            {/if}
          </section>
        {/each}
      </div>
    </div>
  {/if}
</div>
