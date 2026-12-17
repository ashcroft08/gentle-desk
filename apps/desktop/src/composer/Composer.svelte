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
  import { dispatchIntent, pasteImage, removeImage } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import { promptWithPaths } from './attach'
  import { emptyDraft, attachPaths, withoutPath, type AttachmentDraft } from './attachment-draft'
  import type { ComposerProps } from './props'
  import AttachButton from './AttachButton.svelte'
  import ImageShots from './ImageShots.svelte'
  import Attachments from './Attachments.svelte'
  import BranchChip from './BranchChip.svelte'
  import ContextRail from './ContextRail.svelte'
  import FolderChip from './FolderChip.svelte'
  import ModelChip from './ModelChip.svelte'
  import { SEND_WHY_ID, composerCopy } from './copy'
  import { watchDrops } from './drop'
  import { fittedHeight, shouldSend } from './keys'
  import { clipboardHasImage } from './paste'
  import SendButton from './SendButton.svelte'
  import { composerStateOf } from './state'
  import StopButton from './StopButton.svelte'
  import DictationRow from './DictationRow.svelte'
  import VoiceCard from './VoiceCard.svelte'
  import VoiceRecording from './VoiceRecording.svelte'
  import { createDictation } from './voice.svelte'

  let { chat, mark = null, images = [], imagesNotice = null, chip = null, contextUsage = null, folder = null, branch = null, voice = null }: ComposerProps = $props()

  /** The composer's own words in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(composerCopy(language.current))

  /** The drafts, one per chat id, kept for as long as the box is on screen. */
  let drafts = $state<Record<string, string>>({})
  /** The attachment draft, one per chat id (S5: chips survive a rekey and a
   * switch, and clear only when that chat's message is sent). */
  let chipDrafts = $state<Record<string, AttachmentDraft>>({})
  /** The textarea itself, for the focus and the height measurement. */
  let box = $state<HTMLTextAreaElement | null>(null)
  /** The chat whose draft the box holds, so a switch loads the new one once. */
  let shown: string | null = null
  /** The chat the rekey/dictation effect last saw. */
  let lastChat: string | null = null
  /** Whether files are being dragged over the window: the composer says so. */
  let dropping = $state(false)

  const rule = $derived(composerStateOf(mark, copy))
  const text = $derived(chat === null ? '' : (drafts[chat] ?? ''))
  /** The chips of the message being written in THIS chat, and why the last
   * attach refused anything, as one draft (`./attachment-draft`). */
  const draft = $derived(
    chat === null ? emptyDraft() : (chipDrafts[chat] ?? emptyDraft()),
  )

  /**
   * This chat's dictation (voice-dictation T2): the states, the clock of a
   * recording, the one insert of a delivered transcript and the caret it puts back
   * all live in `./voice.svelte`, and this is the box it writes into.
   */
  const dictation = createDictation({
    voice: () => voice,
    chat: () => chat,
    draft: () => text,
    write: (value) => {
      if (chat !== null) drafts = { ...drafts, [chat]: value }
    },
    box: () => box,
    copy: () => copy,
  })

  /** A recording and a transcription both hold the send back, as the artboard draws. */
  const busy = $derived(dictation.mode === 'recording' || dictation.mode === 'transcribing')

  /**
   * Whether a send would do anything: a chat, an unlocked composer that takes a
   * prompt now, and real text or chips. A working chat takes a queued prompt
   * (S3); a chat that already holds one queued prompt waits for it to dispatch,
   * so Send stays disabled and the draft stays where it is.
   */
  const sendable = $derived(
    chat !== null &&
      !rule.disabled &&
      !rule.queued &&
      !busy &&
      (text.trim() !== '' || draft.attached.length > 0),
  )

  /** A fresh chat's `new-N` becoming the stored chat it opened: the same chat. */
  function isRekey(from: string, to: string): boolean {
    return /^new-\d+$/.test(from) && to.startsWith('session:')
  }

  /** Writes one chat's chip draft, forgetting an empty one so no chat leaks a row. */
  function setChips(chatId: string, next: AttachmentDraft): void {
    const all = { ...chipDrafts }
    if (next.attached.length === 0 && next.attachNotice === null) delete all[chatId]
    else all[chatId] = next
    chipDrafts = all
  }

  // A new chat's rekey from `new-N` to its stored session id moves its text and
  // chips instead of orphaning them under the old id (S5). Another chat starts
  // on its own draft; the message of the one left behind is kept for its return.
  $effect.pre(() => {
    const open = chat
    if (open === lastChat) return
    const previous = lastChat
    lastChat = open
    if (previous !== null && open !== null && isRekey(previous, open)) {
      if (drafts[previous] !== undefined) {
        const moved = { ...drafts }
        const value = moved[previous]
        delete moved[previous]
        if (moved[open] === undefined) moved[open] = value
        drafts = moved
      }
      if (chipDrafts[previous] !== undefined) {
        const moved = { ...chipDrafts }
        const value = moved[previous]
        delete moved[previous]
        if (moved[open] === undefined) moved[open] = value
        chipDrafts = moved
      }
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
  function typed(event: Event): void {
    if (chat === null) return
    // The note of the last dictation belongs to the moment it landed: the first
    // key typed after it says the person read it and moved on.
    dictation.typed()
    const value = (event.currentTarget as HTMLTextAreaElement).value
    drafts = { ...drafts, [chat]: value }
  }

  function keyed(event: KeyboardEvent): void {
    // Escape stops a running turn, the same Abort the Stop button sends; with
    // nothing running it keeps the meaning the box gives it.
    if (event.key === 'Escape' && rule.mode === 'stop') {
      event.preventDefault()
      void dispatchIntent({ type: 'Abort' })
      return
    }
    // Only a send takes the Enter: with nothing to send, or a chat that cannot
    // take a prompt, the key keeps the meaning the box gives it.
    if (!shouldSend(event) || !sendable) return
    event.preventDefault()
    send()
  }

  function submitted(event: SubmitEvent): void {
    event.preventDefault()
    send()
  }
  /** The clip and the drop both land here (T4, S3, R6): Rust says what each
   * path is, an image keeps the road it already had, every other file becomes a
   * chip, and a refused path draws ONE line instead. A picker or drop that
   * arrives after the chat changed attaches nothing: the chips belong to the
   * message of the chat they were chosen for. */
  async function attach(paths: string[]): Promise<void> {
    if (chat === null || paths.length === 0) return
    const chosenFor = chat
    const next = await attachPaths(draft, chat, paths, folder?.path ?? null, copy.attachFailed)
    if (chat !== chosenFor || next === null) return
    setChips(chosenFor, next)
  }

  /**
   * The image the clipboard holds, pasted into this message (paste-screenshot T2,
   * S1, S3, S5): Rust reads the bitmap and answers the slice, exactly as a drop
   * does. A browser copy carries an image AND text/html + a URL; the image wins,
   * so that paste is taken from the box and the HTML/URL text is never pasted
   * beside it. A clipboard holding only TEXT is the box's own paste and typing it
   * reads as it always did - the default is never prevented without an image.
   */
  function pasted(event: ClipboardEvent): void {
    if (chat === null) return
    if (clipboardHasImage(event.clipboardData)) event.preventDefault()
    void pasteImage()
  }

  /** Takes one chip away before the send. Nothing is sent and nothing is read;
   * a file outside the chat's folder is attached like any other (R5). */
  function remove(path: string): void {
    if (chat === null) return
    setChips(chat, withoutPath(draft, path))
  }

  /**
   * Sends the trimmed draft with the chips' whole paths below it, one per line
   * (T4, S3, R6), and clears both. A message with no text and only files is a
   * send like any other; the chips are cleared once it is dispatched, never on
   * an attach.
   */
  function send(): void {
    if (!sendable || chat === null) return
    const value = promptWithPaths(
      text,
      draft.attached.map((view) => view.path),
    )
    if (value === '') return
    drafts = { ...drafts, [chat]: '' }
    setChips(chat, emptyDraft())
    void dispatchIntent({ type: 'SendPrompt', data: { text: value } })
    box?.focus()
  }

  /** Takes one attached image away. Nothing is sent; Rust answers the slice. */
  function take(id: string): void {
    void removeImage(id)
  }
</script>

<div class="composer-dock">
  {#if dropping}
    <p class="drop">{copy.dropHint}</p>
  {/if}
  {#if images.length > 0}
    <ImageShots {images} {copy} onTake={take} />
  {/if}
  <ContextRail usage={contextUsage} />
  <VoiceCard {...dictation.card} />
  <form class="composer" class:over={dropping} onsubmit={submitted}>
    <Attachments attachments={draft.attached} onRemove={remove} />
    {#if draft.attachNotice !== null}
      <p class="attach-failed" role="alert">{draft.attachNotice}</p>
    {/if}
    {#if dictation.mode === 'recording'}
      <VoiceRecording elapsed={dictation.elapsed} onCancel={dictation.cancel} onDone={dictation.stop} />
    {:else}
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
      ></textarea>
    {/if}
    <div class="row">
      <span class="grp"><AttachButton label={copy.attachFiles} disabled={chat === null} onPick={attach} /></span>
      <span class="grp"><ModelChip {chip} /></span>
      <span class="grp"><FolderChip {folder} /><BranchChip {branch} /></span>
      <DictationRow
        mode={dictation.mode}
        note={dictation.note}
        disabled={dictation.disabled}
        onPress={dictation.press}
      />
      {#if rule.mode === 'stop'}
        <StopButton onStop={() => dispatchIntent({ type: 'Abort' })} />
      {/if}
      <SendButton
        disabled={rule.disabled || rule.queued || busy}
        describedBy={rule.reason !== null ? SEND_WHY_ID : null}
      />
    </div>
  </form>
  {#if rule.queued}
    <p class="why" role="status">{copy.queuedHint}</p>
  {/if}
  {#if rule.reason !== null}
    <p class="why" id={SEND_WHY_ID}>{rule.reason}</p>
  {/if}
  {#if imagesNotice !== null}
    <p class="refused" role="status">{imagesNotice}</p>
  {/if}
  <p class="keys">
    {rule.queued
      ? copy.keysHintQueued
      : rule.mode === 'stop'
        ? copy.keysHintWorking
        : copy.keysHint}
  </p>
</div>
