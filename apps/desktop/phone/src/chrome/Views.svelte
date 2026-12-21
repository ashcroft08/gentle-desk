<script lang="ts">
  // The conversation screen's six tabs, Chat | Tareas | Agentes | Panel |
  // Archivos | Perfil (phone-redesign T3, S1; pwa-parity S9, S10, S11): one
  // tablist, the selected view marked for a screen reader, the task fraction and
  // the agent count beside their words, and the keyboard walking the tabs as
  // `role=tab` promises.
  import type {
    PanelTodoView_Serialize as Todo,
    PhoneAgentsView_Serialize as Agents,
  } from '../../../src/phone/contract'
  import type { PhoneCopy } from '../copy'
  import { taskBadge } from '../tasks'
  import { CHAT_VIEWS, nextView, type ChatView } from '../views'

  let {
    view,
    agents,
    tasks = null,
    todo = null,
    copy,
    onSelect,
  }: {
    /** The view drawn right now. */
    view: ChatView
    /** How many agents this chat lists, drawn beside the word. */
    agents: number
    /** A pre-phone-todo caller's helper summary; `todo` is the live source. */
    tasks?: Agents | null
    /** The chat's todo, for the Tareas tab's fraction badge. */
    todo?: Todo | null
    copy: PhoneCopy
    onSelect: (view: ChatView) => void
  } = $props()

  const TABS = CHAT_VIEWS
  const taskText = $derived(
    todo !== null ? taskBadge(todo) : tasks === null ? null : legacyBadge(tasks),
  )

  /** The badge a helper-summary fixture draws; the live app hands `todo`. */
  function legacyBadge(summary: Agents): string | null {
    return summary.total > 0 ? `${summary.finished}/${summary.total}` : null
  }

  function labelOf(tab: ChatView): string {
    switch (tab) {
      case 'chat':
        return copy.chat
      case 'tasks':
        return copy.tasks
      case 'agents':
        return copy.agents
      case 'panel':
        return copy.panel
      case 'files':
        return copy.files
      case 'profile':
        return copy.profile
    }
  }

  /** Walks the tablist with the keyboard, which is what `role=tab` promises. */
  function keydown(event: KeyboardEvent, index: number): void {
    const target = nextView(TABS[index], event.key)
    if (target === null) return
    event.preventDefault()
    onSelect(target)
    const buttons = (event.currentTarget as HTMLElement | null)?.parentElement?.querySelectorAll(
      '[role="tab"]',
    )
    ;(buttons?.[TABS.indexOf(target)] as HTMLElement | undefined)?.focus()
  }
</script>

<div class="pwa-seg" role="tablist" aria-label={copy.views}>
  {#each TABS as tab, index (tab)}
    <button
      class="pwa-sg"
      type="button"
      role="tab"
      aria-selected={view === tab}
      tabindex={view === tab ? 0 : -1}
      onclick={() => onSelect(tab)}
      onkeydown={(event) => keydown(event, index)}
    >
      {labelOf(tab)}
      {#if tab === 'tasks' && taskText !== null}
        <span class="pwa-n">{taskText}</span>
      {:else if tab === 'agents' && agents > 0}
        <span class="pwa-n">{agents}</span>
      {/if}
    </button>
  {/each}
</div>
