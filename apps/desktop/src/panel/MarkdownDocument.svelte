<script lang="ts">
  // The file drawer's markdown document preview (file-preview-editor T5):
  // renders the sanitized document html and resolves local workspace images
  // through the tokenized media read, so a README draws its local pictures
  // (centered hero included) while a remote image stays alt text and never
  // reaches the network.
  import { untrack } from 'svelte'
  import Markdown from '../thread/Markdown.svelte'
  import { renderMarkdownDocument } from '../thread/markdown'
  import { workspaceMedia } from './workspace-bridge'
  import { resolveDocumentImages } from './markdown-document'

  let {
    text,
    folder,
    path,
    onOpenFile = null,
  }: {
    text: string
    folder: string
    path: string
    onOpenFile?: ((path: string) => void) | null
  } = $props()

  let html = $state('')
  let seq = 0
  const media = new Map<string, string>()

  $effect(() => {
    const source = text
    const dir = folder
    const file = path
    const token = untrack(() => {
      seq += 1
      return seq
    })
    const rendered = renderMarkdownDocument(source)
    // A document with images is only committed to the DOM once every img is
    // resolved: before that pass a remote src would be fetched by the webview
    // and a relative one would hit the app origin.
    if (!rendered.includes('<img')) {
      html = rendered
      return
    }
    const prefix = `${dir}\u0000`
    void resolveDocumentImages(rendered, file, async (relative) => {
      const key = `${prefix}${relative}`
      const known = media.get(key)
      if (known !== undefined) return known
      const answer = await workspaceMedia(dir, relative)
      if (!answer.ok || !answer.media.mime.startsWith('image/')) return null
      if (media.size > 128) media.clear()
      media.set(key, answer.media.url)
      return answer.media.url
    }).then((resolved) => {
      if (token === seq) html = resolved
    })
  })
</script>

<Markdown {html} {folder} {onOpenFile} />
