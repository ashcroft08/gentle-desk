<script lang="ts">
  // The prompt box (01a, `.composer`): one textarea that grows with what is
  // typed, and one button that is Send or Stop depending on the chat's state.
  //
  // Four things live here and nowhere else, because they are the view's own
  // business (S2: Rust owns the state, not the text being typed):
  //
  // - one draft per chat, so switching chats and coming back finds the text;
  // - the keyboard: Enter sends, Shift+Enter is a newline, and an Enter that
  //   commits an IME composition belongs to the candidate list;
  // - the focus: the box takes it when a chat opens and keeps it after a send,
  //   and Escape never touches the draft;
  // - the attachments: the clip and the drop name PATHS, Rust says what each one
  //   is, an image keeps the road it already had (a thumbnail served from Rust)
  //   and every other file becomes a chip whose path the send appends below the
  //   text (`./attach`, `./drop`). Attaching never sends, and a file outside the
  //   chat's folder attaches anyway and says so (R5).
  //
  // The microphone (voice-dictation T2, S1, S3-S6) is the fifth: it records through
  // the child's own voice domain, puts the transcript where the caret was, and
  // NEVER sends it (S1, S5, S6): `./voice.svelte` holds its state and its rules, and
  // this box is only what it writes into.
  import { dispatchIntent } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import { createComposerActions } from './actions'
  import { createDraftState, isRekey } from './draft-state.svelte'
  import { createImageMarkers, markerOf } from './image-markers'
  import type { ComposerProps } from './props'
  import Icon from '../icons/Icon.svelte'
  import AttachButton from './AttachButton.svelte'
  import ImageShots from './ImageShots.svelte'
  import Attachments from './Attachments.svelte'
  import ContextChip from './ContextChip.svelte'
  import FolderChip from './FolderChip.svelte'
  import ModelChip from './ModelChip.svelte'
  import { SEND_WHY_ID, composerCopy } from './copy'
  import { watchDrops } from './drop'
  import { fittedHeight } from './keys'
  import SendButton from './SendButton.svelte'
  import { composerStateOf } from './state'
  import StopButton from './StopButton.svelte'
  import DictationRow from './DictationRow.svelte'
  import VoiceCard from './VoiceCard.svelte'
  import VoiceRecording from './VoiceRecording.svelte'
  import { createDictation } from './voice.svelte'
  import { splitMarkers } from './text-tokens'

  let { chat, mark = null, images = [], imagesNotice = null, queued = [], chip = null, contextUsage = null, folder = null, voice = null }: ComposerProps = $props()

  /** The composer's own words in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(composerCopy(language.current))

  /** The drafts, one text and one attachment draft per chat id. */
  const draftStore = createDraftState()
  /** The textarea itself, for the focus and the height measurement. */
  let box = $state<HTMLTextAreaElement | null>(null)
  /** The token mirror behind the textarea, kept scrolled with it. */
  let mirror = $state<HTMLDivElement | null>(null)
  /** Keeps the mirror at the textarea's own scroll offset when it scrolls. */
  function keepMirror(): void {
    if (box !== null && mirror !== null) mirror.scrollTop = box.scrollTop
  }
  /** The chat whose draft the box holds, so a switch loads the new one once. */
  let shown: string | null = null
  /** The chat the rekey/dictation effect last saw. */
  let lastChat: string | null = null
  /** Whether files are being dragged over the window: the composer says so. */
  let dropping = $state(false)
  /** The `[img#N]` marker sync: accepted image ids, captured caret, draft edits (S1). */
  const markers = createImageMarkers(draftStore, () => box)

  const rule = $derived(composerStateOf(mark, copy, queued.length))
  const text = $derived(draftStore.text(chat))
  /** The chips of the message being written in THIS chat, and why the last
   * attach refused anything, as one draft (`./attachment-draft`). */
  const draft = $derived(draftStore.draft(chat))

  /**
   * This chat's dictation (voice-dictation T2): the states, the clock of a
   * recording, the one insert of a delivered transcript and the caret it puts back
   * all live in `./voice.svelte`, and this is the box it writes into.
   */
  const dictation = createDictation({
    voice: () => voice, chat: () => chat, draft: () => text,
    write: (value) => { if (chat !== null) draftStore.setText(chat, value) },
    box: () => box, copy: () => copy,
  })

  /** A recording and a transcription both hold the send back, as the artboard draws. */
  const busy = $derived(dictation.mode === 'recording' || dictation.mode === 'transcribing')

  /** While the child records, the composer is a dimmed ghost behind the floating pill. */
  const recording = $derived(dictation.mode === 'recording')

  /**
   * Whether a send would do anything: a chat, an unlocked composer that takes a
   * prompt now, and real text or chips. A working chat takes a queued prompt
   * (S3); a chat that already holds one queued prompt waits for it to dispatch,
   * so Send stays disabled and the draft stays where it is.
   */
  const sendable = $derived(chat !== null && !rule.disabled && !rule.queued && !busy && (text.trim() !== '' || draft.attached.length > 0))

  const { attach, pasted, remove, editQueued, take, typed, keyed, submitted } =
    createComposerActions({
      chat: () => chat,
      text: () => text,
      draft: () => draft,
      sendable: () => sendable,
      stopMode: () => rule.mode === 'stop',
      folderPath: () => folder?.path ?? null,
      copy: () => copy,
      box: () => box,
      images: () => images,
      dictationTyped: () => dictation.typed(),
      store: draftStore,
      markers,
    })

  // A new chat's rekey from `new-N` to its stored session id moves its text and
  // chips instead of orphaning them under the old id (S5). Another chat starts
  // on its own draft; the message of the one left behind is kept for its return.
  $effect.pre(() => {
    const open = chat
    if (open === lastChat) return
    const previous = lastChat
    lastChat = open
    if (previous !== null && open !== null && isRekey(previous, open)) {
      draftStore.rekey(previous, open)
    }
    // The dictation's own one-shots belong to a chat too: the card, the note and
    // the sequence already inserted are forgotten with it.
    dictation.reset()
  })

  // Opening a chat, or starting one, puts the cursor where the user will type.
  // It runs only when the chat changes, never on every keystroke.
  $effect(() => {
    const open = chat
    if (open === null || open === shown) return
    shown = open
    box?.focus()
  })

  // One drop listener for as long as the composer is on screen: Tauri's own
  // event, because a dropped `File` has no path to give. What arrives is a
  // decision (`dropAction`), and a drop of paths asks Rust to read them.
  $effect(() => {
    let stop: (() => void) | null = null
    let live = true
    void watchDrops((action) => {
      dropping = action.kind === 'over'
      if (action.kind === 'drop' && action.paths.length > 0) void attach(action.paths)
    }).then((off) => {
      if (live) stop = off
      else off()
    })
    return () => {
      live = false
      stop?.()
    }
  })

  // Each image Rust actually accepted gets its `[img#N]` marker in the draft,
  // in attach order and at the caret captured when the attach started (S1).
  $effect(() => {
    markers.sync(chat, images)
  })

  // The box grows with what is typed, up to the artboard's maximum.
  $effect(() => {
    // Reading the draft is what makes this follow a push and the typing alike.
    void text
    if (box === null) return
    // A browser reports scrollHeight as at least the current height, so the
    // old size must be dropped first: without this reset a box that grew with
    // a long draft keeps measuring itself as grown after the send (L9).
    box.style.height = 'auto'
    const height = fittedHeight(box.scrollHeight)
    box.style.height = height === 0 ? 'auto' : `${height}px`
  })
</script>

<div class="composer-dock">
  {#if queued.length > 0 && !recording}
    <ul class="queued" aria-label={copy.queuedListLabel}>
      {#each queued as item (item.id)}
        <li class="queued-item">
          <span class="qt" title={item.text}>{item.text}</span>
          <button
            type="button"
            class="qedit"
            aria-label={`${copy.editQueued}: ${item.text}`}
            onclick={() => editQueued(item)}
          >
            <Icon name="pencil" size={12} /><span>{copy.editQueued}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if dropping}
    <p class="drop">{copy.dropHint}</p>
  {/if}
  {#if !recording}
    <VoiceCard {...dictation.card} />
  {/if}
  <div class="composer-stage">
    <form class="composer" class:over={dropping} class:ghost={recording} onsubmit={submitted}
      aria-hidden={recording ? 'true' : undefined} {...{ inert: recording ? true : undefined }}>
      {#if !recording}
        {#if images.length > 0}
          <ImageShots {images} {copy} onTake={take} />
        {/if}
        <Attachments attachments={draft.attached} onRemove={remove} />
        {#if draft.attachNotice !== null}<p class="attach-failed" role="alert">{draft.attachNotice}</p>{/if}
      {/if}
      <div class="msg-box">
        <!-- The visible text, with each `[img#N]` marker drawn as a chip; the
             textarea above it keeps the plain text, the caret and the input. -->
        <div class="msg-mirror" aria-hidden="true" bind:this={mirror}>
          {#each splitMarkers(text) as token, index (index)}
            {#if token.kind === 'image'}
              <span class="tok-wrap">
                <span class="tok-sizer">{markerOf(token.n)}</span>
                <span class="tok"><Icon name="image" size={12} /><span>#{token.n}</span></span>
              </span>
            {:else}{token.value}{/if}
          {/each}
        </div>
        <textarea
          id="msg"
          rows="1"
          aria-label={copy.messageLabel}
          placeholder={copy.messagePlaceholder}
          bind:this={box}
          value={text}
          oninput={typed}
          onkeydown={keyed}
          onpaste={pasted}
          onscroll={keepMirror}
        ></textarea>
      </div>
      <div class="row">
        {#if !recording}<span class="grp"><AttachButton label={copy.attachFiles} disabled={chat === null} onPick={attach} /></span>{/if}
        <span class="grp"><ModelChip {chip} /></span>
        <span class="grp"><FolderChip {folder} /></span>
        {#if !recording}
          <span class="grp"><ContextChip usage={contextUsage} /></span>
          <DictationRow mode={dictation.mode} note={dictation.note} disabled={dictation.disabled} onPress={dictation.press} />
          {#if rule.mode === 'stop'}<StopButton onStop={() => dispatchIntent({ type: 'Abort' })} />{/if}
          <SendButton disabled={rule.disabled || rule.queued || busy} describedBy={rule.reason !== null ? SEND_WHY_ID : null} />
        {/if}
      </div>
    </form>
    {#if recording}<VoiceRecording elapsed={dictation.elapsed} onCancel={dictation.cancel} onDone={dictation.stop} />{/if}
  </div>
  {#if recording}
    <p class="esc">{copy.voice.voiceEscHint}</p>
  {:else}
    {#if rule.reason !== null}<p class="why" id={SEND_WHY_ID}>{rule.reason}</p>{/if}
    {#if imagesNotice !== null}<p class="refused" role="status">{imagesNotice}</p>{/if}
    <p class="keys">
      {rule.queued
        ? copy.keysHintQueued
        : rule.mode === 'stop'
          ? copy.keysHintWorking
          : copy.keysHint}
    </p>
  {/if}
</div>
