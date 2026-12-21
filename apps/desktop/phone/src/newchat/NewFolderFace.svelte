<script lang="ts">
  // The new-chat sheet's "New folder" face (pwa-parity S5): says where the folder
  // goes (the chosen workspace, or the home folder), takes its name and asks the
  // sheet to create it with the desktop's own rule. The name stays on every
  // refusal; a blank name is never sent.
  import type { Failure } from '../act'
  import type { NewChatCopy } from './copy'

  let {
    copy,
    parent,
    busy = false,
    failure = null,
    onCreate,
    onCancel,
  }: {
    copy: NewChatCopy
    /** The label the folder goes inside: the chosen workspace or the home. */
    parent: string
    busy?: boolean
    failure?: Failure | null
    onCreate: (name: string) => void
    onCancel: () => void
  } = $props()

  let name = $state('')
  const wanted = $derived(name.trim())

  function submit(): void {
    if (busy || wanted === '') return
    onCreate(wanted)
  }

  function keyed(ev: KeyboardEvent): void {
    if (ev.key === 'Enter') {
      ev.preventDefault()
      submit()
    }
  }
</script>

<div class="pwa-lbl">{copy.parentLabel}</div>
<p class="pwa-sheet-p">{parent}</p>
<label class="pwa-lbl" for="pwa-ws-name">{copy.folderName}</label>
<input
  id="pwa-ws-name"
  class="pwa-field"
  type="text"
  autocomplete="off"
  spellcheck="false"
  placeholder={copy.folderName}
  aria-label={copy.folderName}
  disabled={busy}
  bind:value={name}
  onkeydown={keyed}
/>
{#if failure !== null}
  <p class="pwa-note-warn" role="alert">{copy.refusals[failure]}</p>
{/if}
<div class="pwa-row">
  <button class="pwa-opt pwa-pri" type="button" disabled={busy || wanted === ''} onclick={submit}>
    {busy ? copy.creating : copy.create}
  </button>
  <button class="pwa-opt" type="button" disabled={busy} onclick={onCancel}>{copy.cancel}</button>
</div>
