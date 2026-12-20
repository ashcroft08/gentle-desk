<script lang="ts">
  // Compact built-in file type icons for the Cambios explorer (VS Code-style
  // extension badges without shipping a whole icon theme or loading from disk):
  // one small colored SVG glyph per common extension/name, generic file otherwise.
  import Icon from '../icons/Icon.svelte'

  let { name, size = 14 }: { name: string; size?: number } = $props()

  interface Badge {
    label: string
    color: string
  }

  const BY_NAME: Record<string, Badge> = {
    'package.json': { label: 'NPM', color: '#e05252' },
    'package-lock.json': { label: 'NPM', color: '#e05252' },
    'cargo.toml': { label: 'RS', color: '#dea584' },
    'cargo.lock': { label: 'RS', color: '#dea584' },
    'readme.md': { label: 'MD', color: '#519aba' },
    'license': { label: 'LIC', color: '#c7a96b' },
    'license.md': { label: 'LIC', color: '#c7a96b' },
    '.gitignore': { label: 'GIT', color: '#f14e32' },
    '.gitattributes': { label: 'GIT', color: '#f14e32' },
    'dockerfile': { label: 'DKR', color: '#4b9bd9' },
  }

  const BY_EXT: Record<string, Badge> = {
    ts: { label: 'TS', color: '#4f9fe8' },
    tsx: { label: 'TS', color: '#4f9fe8' },
    mts: { label: 'TS', color: '#4f9fe8' },
    js: { label: 'JS', color: '#e8c547' },
    jsx: { label: 'JS', color: '#e8c547' },
    mjs: { label: 'JS', color: '#e8c547' },
    cjs: { label: 'JS', color: '#e8c547' },
    json: { label: '{}', color: '#e8c547' },
    jsonc: { label: '{}', color: '#e8c547' },
    jsonl: { label: '{}', color: '#e8c547' },
    md: { label: 'MD', color: '#519aba' },
    mdx: { label: 'MD', color: '#519aba' },
    rs: { label: 'RS', color: '#dea584' },
    py: { label: 'PY', color: '#4b8bbe' },
    html: { label: '<>', color: '#e34f26' },
    htm: { label: '<>', color: '#e34f26' },
    xml: { label: '<>', color: '#8bc34a' },
    css: { label: '#', color: '#42a5f5' },
    scss: { label: '#', color: '#cf649a' },
    less: { label: '#', color: '#5b8dd6' },
    sh: { label: '>_', color: '#89e051' },
    bash: { label: '>_', color: '#89e051' },
    zsh: { label: '>_', color: '#89e051' },
    ps1: { label: 'PS', color: '#5c9fd6' },
    bat: { label: 'BAT', color: '#9aa4b2' },
    cmd: { label: 'CMD', color: '#9aa4b2' },
    yml: { label: 'YML', color: '#d16d6d' },
    yaml: { label: 'YML', color: '#d16d6d' },
    toml: { label: 'TML', color: '#b56b45' },
    lock: { label: 'LK', color: '#9aa4b2' },
    txt: { label: 'TXT', color: '#9aa4b2' },
    log: { label: 'LOG', color: '#9aa4b2' },
    csv: { label: 'CSV', color: '#89e051' },
    pdf: { label: 'PDF', color: '#e5534b' },
    png: { label: 'IMG', color: '#a78bfa' },
    jpg: { label: 'IMG', color: '#a78bfa' },
    jpeg: { label: 'IMG', color: '#a78bfa' },
    gif: { label: 'IMG', color: '#a78bfa' },
    webp: { label: 'IMG', color: '#a78bfa' },
    bmp: { label: 'IMG', color: '#a78bfa' },
    ico: { label: 'IMG', color: '#a78bfa' },
    svg: { label: 'SVG', color: '#ffb13b' },
    wasm: { label: 'W', color: '#8d7dff' },
    doc: { label: 'DOC', color: '#4b8bbe' },
    docx: { label: 'DOC', color: '#4b8bbe' },
    xls: { label: 'XLS', color: '#43a047' },
    xlsx: { label: 'XLS', color: '#43a047' },
    ppt: { label: 'PPT', color: '#e0643f' },
    pptx: { label: 'PPT', color: '#e0643f' },
  }

  function badgeOf(file: string): Badge | null {
    const lower = file.toLowerCase()
    const named = BY_NAME[lower]
    if (named !== undefined) return named
    const dot = lower.lastIndexOf('.')
    if (dot < 0 || dot === lower.length - 1) return null
    return BY_EXT[lower.slice(dot + 1)] ?? null
  }
</script>

{#if badgeOf(name) !== null}
  {@const badge = badgeOf(name) as Badge}
  {#if badge.label === 'IMG'}
    <svg
      class="fi-icon"
      width={size}
      height={size}
      viewBox="0 0 16 16"
      aria-hidden="true"
      focusable="false"
    >
      <rect x="1" y="1.5" width="14" height="13" rx="2.5" fill={badge.color} fill-opacity="0.16" stroke={badge.color} stroke-width="1.2" />
      <circle cx="5.3" cy="6" r="1.3" fill={badge.color} />
      <path d="M2.5 12.8 6 9.2l2.2 2.1 2.6-2.8 3 4.3" fill="none" stroke={badge.color} stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
  {:else}
    <svg
      class="fi-icon"
      width={size}
      height={size}
      viewBox="0 0 16 16"
      aria-hidden="true"
      focusable="false"
    >
      <rect x="0.75" y="0.75" width="14.5" height="14.5" rx="3.4" fill={badge.color} />
      <text
        x="8"
        y="11.1"
        text-anchor="middle"
        font-family="ui-monospace, 'Cascadia Mono', Consolas, monospace"
        font-size={badge.label.length >= 3 ? 5.8 : 7.8}
        font-weight="800"
        fill={['#e8c547', '#dea584', '#ffb13b', '#c7a96b', '#89e051'].includes(badge.color) ? '#151a21' : '#ffffff'}
      >{badge.label}</text>
    </svg>
  {/if}
{:else}
  <Icon name="file" {size} />
{/if}
