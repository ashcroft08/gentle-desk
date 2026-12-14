<script lang="ts">
  // The chat's pending question, in the composer's own place (phone-access S6 P2,
  // artboard 03-pwa-actions.html: G one at a time where the thumb already is, G2
  // the other three shapes in that same zone).
  //
  // Four rules:
  //
  // - ONE question at a time, and the count the snapshot carries says how many
  //   wait behind it: "Pregunta 1 de N" is drawn when N > 1 and nothing is drawn
  //   when it is the only one (artboard 03-pwa-actions.html, G, L12);
  // - the answer names the id the SNAPSHOT carried, never one this zone kept: an
  //   answer to a question the app no longer waits on is a 409, and the app tells
  //   the phone so;
  // - a 409 is not an error to show: the state moved, so the phone re-reads
  //   (`onStale`) and the new state draws itself. Every other refusal is one quiet
  //   line and the question stays answerable;
  // - one answer per dialog: the zone stays answered - buttons off, pending word
  //   shown - until a snapshot arrives with another question, which is what proves
  //   the answer landed. A tap can never reach the child twice.
  //
  // The three buttons the window draws (Sí / No / Cancelar) are its own words
  // (`src/dialogs/copy.ts`), and the answers are its own shapes
  // (`src/dialogs/answer.ts`), so the phone and the window speak one protocol.
  import { shouldSend } from '../../../src/composer/keys'
  import type { DialogAnswer } from '../../../src/contract/bindings'
  import { CANCELLED, confirmedAnswer, valueAnswer } from '../../../src/dialogs/answer'
  import { dialogsCopy } from '../../../src/dialogs/copy'
  import type { DialogView_Serialize, LanguageView } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import { composerCopy } from './copy'
  import EditText from './EditText.svelte'

  let {
    chat,
    dialog,
    dialogs = 1,
    language,
    act = perform,
    onStale,
  }: {
    /** The chat the question belongs to: the one the snapshot is about. */
    chat: string
    /** The first pending question of that chat, as the snapshot carries it. */
    dialog: DialogView_Serialize
    /** How many questions that chat waits on, this one included (artboard G). */
    dialogs?: number
    language: LanguageView
    act?: Act
    /** The snapshot moved under an answer: read the chat again, quietly. */
    onStale: () => void
  } = $props()

  const copy = $derived(composerCopy(language))
  const words = $derived(dialogsCopy(language))

  let busy = $state(false)
  let failure = $state<Failure | null>(null)
  /** What was typed in an input zone: this zone's own, never pushed (S2). */
  let typed = $state('')
  /** Whether the editor is open full screen (artboard G2's Editar). */
  let editing = $state(false)
  /** The editor's text, kept while it is closed so nothing written is lost. */
  let written = $state<string | null>(null)

  // Nothing here watches the snapshot: the chat screen keys this zone by the
  // question's id, so another question (or none) is a fresh component with fresh
  // state - and that is also what proves the last answer landed.

  /** Answers the question `dialog` is, or says why the app did not take it. */
  async function answer(payload: DialogAnswer): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const outcome = await act({ kind: 'answer', chat, dialog: dialog.id, answer: payload })
    if (outcome.ok) return
    busy = false
    if (outcome.failure === 'stale') {
      onStale()
      return
    }
    failure = outcome.failure
  }

  function keyed(event: KeyboardEvent): void {
    if (!shouldSend(event)) return
    event.preventDefault()
    void answer(valueAnswer(typed))
  }
</script>

{#if editing && dialog.kind === 'Editor'}
  <EditText
    title={dialog.title}
    text={written ?? dialog.prefill ?? ''}
    cancel={words.cancel}
    {copy}
    {busy}
    onSave={(text) => void answer(valueAnswer(text))}
    onBack={(text) => {
      written = text
      editing = false
    }}
  />
{:else}
  <section class="pwa-ask" role="group" aria-label={copy.needsYou}>
    <p class="pwa-ask-k">
      <span>{copy.needsYou}</span>
      {#if dialogs > 1}
        <span class="pwa-ask-n">{copy.questionOf(dialogs)}</span>
      {/if}
    </p>
    {#if dialog.kind === 'Confirm'}
      <p class="pwa-ask-q">{dialog.title}</p>
      {#if dialog.message !== ''}
        <p class="pwa-ask-m">{dialog.message}</p>
      {/if}
      <div class="pwa-row">
        <button
          class="pwa-opt pwa-pri"
          type="button"
          disabled={busy}
          onclick={() => void answer(confirmedAnswer(true))}>{words.yes}</button
        >
        <button
          class="pwa-opt"
          type="button"
          disabled={busy}
          onclick={() => void answer(confirmedAnswer(false))}>{words.no}</button
        >
      </div>
    {:else if dialog.kind === 'Select'}
      <p class="pwa-ask-q">{dialog.title}</p>
      <div class="pwa-opts">
        {#each dialog.options as option (option)}
          <button class="pwa-opt" type="button" disabled={busy} onclick={() => void answer(valueAnswer(option))}>
            {option}
          </button>
        {/each}
      </div>
    {:else if dialog.kind === 'Input'}
      <label class="pwa-ask-q" for="pwa-ask-field">{dialog.title}</label>
      <input
        id="pwa-ask-field"
        class="pwa-field"
        type="text"
        autocomplete="off"
        spellcheck="false"
        placeholder={dialog.placeholder ?? copy.answerPlaceholder}
        disabled={busy}
        bind:value={typed}
        onkeydown={keyed}
      />
      <div class="pwa-row">
        <button
          class="pwa-opt pwa-pri"
          type="button"
          disabled={busy}
          onclick={() => void answer(valueAnswer(typed))}>{copy.respond}</button
        >
        <button class="pwa-opt" type="button" disabled={busy} onclick={() => void answer(CANCELLED)}>
          {words.cancel}
        </button>
      </div>
    {:else}
      <p class="pwa-ask-q">{dialog.title}</p>
      <div class="pwa-row">
        <button class="pwa-opt pwa-pri" type="button" disabled={busy} onclick={() => (editing = true)}>
          {copy.edit}
        </button>
        <button class="pwa-opt" type="button" disabled={busy} onclick={() => void answer(CANCELLED)}>
          {words.cancel}
        </button>
      </div>
    {/if}
    {#if busy}
      <p class="pwa-note" role="status">{copy.answering}</p>
    {:else if failure !== null}
      <p class="pwa-note" role="status">{copy.refusals[failure]}</p>
    {/if}
  </section>
{/if}
