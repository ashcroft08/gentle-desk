<script lang="ts">
  // A select dialog: one button per option, in the order the extension sent
  // them. The focus opens on the first option and the arrows walk the list, so a
  // keyboard user picks one without touching the mouse; Enter answers the option
  // the focus is on, and a click answers the one clicked.
  import { tick } from 'svelte'
  import type { DialogAnswer, DialogView } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { CANCELLED, valueAnswer } from './answer'
  import { dialogsCopy } from './copy'

  /** The RPC select fallback appends this fixed English label for a free answer;
   * it is shown with a pencil and translated for the reader, while the answer
   * sent back keeps the label the extension expects. */
  const FREE_LABEL = 'Type your answer'
  const FREE_PATTERN = /^type\s+(your answer|something)\.?$/i

  let {
    dialog,
    onAnswer,
  }: {
    dialog: Extract<DialogView, { kind: 'Select' }>
    onAnswer: (answer: DialogAnswer, pending?: string) => void
  } = $props()

  /** The Cancel word in the language the dialog is drawn in (D4). */
  const copy = $derived(dialogsCopy(language.current))

  /** The options' buttons, for the focus and the arrow keys. */
  let buttons = $state<HTMLButtonElement[]>([])
  /** Which option the keys act on. */
  let active = $state(0)
  /** Typing the free answer stays in this card; Back returns to the options. */
  let typing = $state(false)
  let freeOption = $state<string | null>(null)
  let custom = $state('')
  let field = $state<HTMLInputElement | null>(null)
  const freeLabel = $derived(language.current === 'es' ? 'Escribe tu respuesta' : FREE_LABEL)
  const backLabel = $derived(copy.back || (language.current === 'es' ? 'Volver a opciones' : 'Back to options'))

  function isFree(option: string): boolean {
    return FREE_PATTERN.test(option.trim()) || option === FREE_LABEL || option === freeLabel
  }

  function shown(option: string): string {
    return language.current === 'es' && isFree(option) ? freeLabel : option
  }

  $effect(() => {
    if (typing) field?.focus()
    else buttons[active]?.focus()
  })

  function keyed(event: KeyboardEvent): void {
    if (typing) return
    const count = dialog.options.length
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      if (count === 0) return
      const step = event.key === 'ArrowDown' ? 1 : count - 1
      active = (active + step) % count
      return
    }
    if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault()
      if (count === 0) return
      active = event.key === 'Home' ? 0 : count - 1
      return
    }
    // A number key picks the option carrying that badge directly.
    if (/^[1-9]$/.test(event.key)) {
      const index = Number(event.key) - 1
      if (index < count) {
        event.preventDefault()
        choose(index)
      }
      return
    }
    // Enter answers the highlighted option here, because a key that arrives at
    // the container has no button of its own to click.
    if (event.key === 'Enter') {
      event.preventDefault()
      choose(active)
    }
  }

  function choose(index: number): void {
    const option = dialog.options[index]
    if (option === undefined) return
    active = index
    if (isFree(option)) {
      freeOption = option
      custom = ''
      typing = true
      return
    }
    onAnswer(valueAnswer(option))
  }

  function back(): void {
    typing = false
    void tick().then(() => buttons[active]?.focus())
  }

  function submitFree(): void {
    if (freeOption === null || custom.trim() === '') return
    onAnswer(valueAnswer(freeOption), custom)
  }

  function escapeBack(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return
    event.preventDefault()
    event.stopPropagation()
    back()
  }
</script>

<svelte:window onkeydown={keyed} />
<h2 class="dt">{dialog.title}</h2>
{#if typing}
  <div class="ask-free">
    <input
      class="field"
      type="text"
      autocomplete="off"
      spellcheck="false"
      aria-label={freeLabel}
      placeholder={freeLabel}
      bind:this={field}
      bind:value={custom}
      onkeydown={(event) => {
        if (event.key === 'Escape') escapeBack(event)
        else if (event.key === 'Enter') {
          event.preventDefault()
          submitFree()
        }
      }}
    />
    <div class="acts">
      <button class="btn back" type="button" onkeydown={escapeBack} onclick={back}>{backLabel}</button>
      <button class="btn primary" type="button" disabled={custom.trim() === ''} onkeydown={escapeBack} onclick={submitFree}>{copy.submit}</button>
    </div>
  </div>
{:else}
  <div class="opts">
    {#each dialog.options as option, index (index)}
      <button
        class="btn opt"
        class:active={index === active}
        class:opt-free={isFree(option)}
        type="button"
        tabindex={index === active ? 0 : -1}
        bind:this={buttons[index]}
        onclick={() => choose(index)}
      >{#if isFree(option)}<span class="opt-icon" aria-hidden="true"><Icon name="pencil" size={13} /></span>{:else}<span class="opt-num" aria-hidden="true" data-num={index + 1}></span>{/if}<span class="opt-label">{shown(option)}</span></button>
    {/each}
  </div>
  <div class="acts">
    <button class="btn ghost" type="button" onclick={() => onAnswer(CANCELLED)}>{copy.cancel}</button>
  </div>
{/if}
