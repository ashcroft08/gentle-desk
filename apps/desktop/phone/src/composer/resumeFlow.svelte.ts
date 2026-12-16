// The flow of a stored session's composer (phone-sessions S4; phone-chat-states
// T1, S4): the session is opened on the computer either by the preview strip's
// "Cargar todo" (`continue` alone) or by sending the draft (`continue`, uploads,
// send). Nothing is cleared on any refusal: the text and attachments stay
// through continue, upload and send failures; one action runs at a time; a
// refusal is one sentence and one action.
import { perform, type Act, type Failure } from '../act'
import { createAttachments } from '../attachments/queue.svelte'
import {
  removeAttachment,
  uploadAttachment,
  type RemoveFn,
  type UploadFn,
} from '../attachments/upload'
import { resume, type Resumed } from '../resume'

/** What one stored session's flow needs to act, and where it lands. */
export type ResumeFlowHost = {
  /** The opaque id a saved row carried: read per attempt, so a route change is honoured. */
  session: () => string
  act?: Act
  /** The upload client; tests inject their own. */
  upload?: UploadFn
  /** The remove client; tests inject their own. */
  remove?: RemoveFn
  /** The flow landed: the shell goes to the chat it answered. */
  onDone: (done: Resumed) => void
}

export function createResumeFlow(host: ResumeFlowHost) {
  const act = host.act ?? perform
  /** The chat the last continue named: empty until then, so uploads wait. */
  let chatId = ''
  const attachments = createAttachments({
    chat: () => chatId,
    upload: (task, onProgress) =>
      host.upload === undefined ? uploadAttachment(task, onProgress) : host.upload(task, onProgress),
    remove: (chat, id) =>
      host.remove === undefined ? removeAttachment(chat, id) : host.remove(chat, id),
  })

  /** What is typed: kept here, and never sent before the session is open. */
  let draft = $state('')
  /** The flow on the wire, so one tap cannot become two. */
  let busy = $state<'send' | 'open' | null>(null)
  /** Why the last flow did not land: one word the copy words. */
  let failure = $state<Failure | null>(null)

  const filled = $derived(draft.trim() !== '')
  const canSend = $derived(
    filled && busy === null && failure === null && attachments.ready,
  )

  /**
   * Opens the session, uploads its held attachments to the chat that continue
   * named, and delivers the draft, keeping all of it if anything refuses.
   *
   * The guard reads the DRAFT and the flow, never `canSend`: a refusal disables
   * the button through that derived value, and "Reintentar" clears the refusal
   * and calls this in the same tick - a derived value would still be saying the
   * old thing, and the retry a refusal offers would do nothing.
   */
  async function send(): Promise<void> {
    const text = draft.trim()
    if (text === '' || busy !== null || !attachments.ready) return
    busy = 'send'
    failure = null
    const done = await resume(act, host.session(), draft, async (chat) => {
      chatId = chat
      return await attachments.flush(chat)
    })
    busy = null
    if (!done.ok) {
      // An attachment upload refusal is already worded by the strip's warning.
      if (done.stage !== 'upload') failure = done.failure
      return
    }
    if (done.sent) draft = ''
    attachments.clear()
    host.onDone(done)
  }

  /** Opening without a message: the same call, with nothing to say in the session. */
  async function openOnly(): Promise<void> {
    if (busy !== null) return
    busy = 'open'
    failure = null
    const done = await resume(act, host.session(), null)
    busy = null
    if (!done.ok) {
      failure = done.failure
      return
    }
    attachments.clear()
    host.onDone(done)
  }

  /** The one action a refusal leaves: the same flow again, with the text kept. */
  function retry(): void {
    failure = null
    if (filled) void send()
    else void openOnly()
  }

  return {
    get draft() {
      return draft
    },
    set draft(value: string) {
      draft = value
    },
    get busy() {
      return busy
    },
    get failure() {
      return failure
    },
    get canSend() {
      return canSend
    },
    get attachments() {
      return attachments
    },
    send,
    openOnly,
    retry,
    dispose: () => attachments.dispose(),
  }
}
