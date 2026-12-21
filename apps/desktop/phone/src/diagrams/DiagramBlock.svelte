<script lang="ts">
  // One D2 diagram in a phone reply (pwa-parity S12, T14): the phone cannot
  // compile D2 under its CSP, so the computer draws it with its installed CLI
  // through `POST api/diagram` and the phone renders that SVG inline. A refusal
  // keeps the source visible with one sentence and Retry.
  import { onDestroy, untrack } from 'svelte'
  import type { LanguageView } from '../../../src/phone/contract'
  import { perform, type Act, type ActOutcome, type Failure } from '../act'
  import { cachedDiagram, rememberDiagram } from './cache'
  import { diagramCopy, diagramFailureText } from './copy'
  import {
    currentDiagramTheme,
    currentDocumentLanguage,
    type DiagramTheme,
  } from './theme'

  let {
    source,
    act = perform,
    language = null,
  }: {
    source: string
    act?: Act
    language?: LanguageView | null
  } = $props()

  let theme = $state<DiagramTheme>(currentDiagramTheme())
  let docLang = $state<LanguageView>(currentDocumentLanguage())
  let loading = $state(true)
  let svg = $state<string | null>(null)
  let failure = $state<Failure | null>(null)
  let seq = 0

  const copy = $derived(diagramCopy(language ?? docLang))

  async function draw(requestedSource: string, inTheme: DiagramTheme, mine: number): Promise<void> {
    let outcome: ActOutcome
    try {
      outcome = await act({ kind: 'diagram', source: requestedSource, theme: inTheme })
    } catch {
      if (mine !== seq) return
      loading = false
      failure = 'network'
      return
    }
    if (mine !== seq) return
    loading = false
    if (outcome.ok && typeof outcome.svg === 'string') {
      svg = outcome.svg
      rememberDiagram(inTheme, requestedSource, outcome.svg)
      return
    }
    failure = outcome.ok ? 'refused' : outcome.failure
  }

  function load(requestedSource: string, inTheme: DiagramTheme, bypassCache: boolean): void {
    const mine = ++seq
    loading = true
    failure = null
    svg = null
    if (!bypassCache) {
      const hit = cachedDiagram(inTheme, requestedSource)
      if (hit !== undefined) {
        loading = false
        svg = hit
        return
      }
    }
    void draw(requestedSource, inTheme, mine)
  }

  $effect(() => {
    const requestedSource = source
    const inTheme = theme
    untrack(() => load(requestedSource, inTheme, false))
  })

  // The card follows the page's appearance and language: a theme switch posts
  // the other theme (the client cache keeps both), and `lang` re-words the copy.
  $effect(() => {
    if (typeof MutationObserver === 'undefined') return
    const observer = new MutationObserver(() => {
      theme = currentDiagramTheme()
      docLang = currentDocumentLanguage()
    })
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['data-theme', 'lang'],
    })
    return () => observer.disconnect()
  })

  $effect(() => {
    if (typeof matchMedia !== 'function') return
    const media = matchMedia('(prefers-color-scheme: dark)')
    const onChange = (): void => {
      theme = currentDiagramTheme()
    }
    if (typeof media.addEventListener === 'function') media.addEventListener('change', onChange)
    else media.addListener?.(onChange)
    return () => {
      if (typeof media.removeEventListener === 'function') {
        media.removeEventListener('change', onChange)
      } else media.removeListener?.(onChange)
    }
  })

  onDestroy(() => {
    seq += 1
  })
</script>

{#if loading}
  <div class="dg dg-quiet pwa-dg" role="status">{copy.loading}</div>
{:else if failure !== null || svg === null}
  <div class="dg dg-error pwa-dg" role="status">
    <div class="dg-head">
      <span class="dg-tag">{copy.tag}</span>
    </div>
    <p class="dg-msg">{diagramFailureText(copy, failure)}</p>
    <pre class="dg-src"><code>{source}</code></pre>
    <button
      class="dg-btn pwa-dg-retry"
      type="button"
      onclick={() => load(source, theme, true)}>{copy.retry}</button
    >
  </div>
{:else}
  <figure class="dg pwa-dg">
    <div class="dg-head">
      <span class="dg-tag">{copy.tag}</span>
    </div>
    <div class="pwa-dg-svg">
      <!-- The SVG is the computer's D2 CLI output for this reply's d2 block;
           labels are escaped by D2 and the source never becomes raw html. -->
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      {@html svg}
    </div>
  </figure>
{/if}
