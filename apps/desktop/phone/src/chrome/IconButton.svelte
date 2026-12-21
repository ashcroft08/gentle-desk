<script lang="ts">
  // A compact 44px icon-only action shared by the phone's secondary controls.
  // The visible glyph is decorative; aria-label and title carry the same name
  // the text button used to expose.
  import Icon from '../../../src/icons/Icon.svelte'
  import type { IconName } from '../../../src/icons/shapes'

  let {
    icon,
    label,
    variant = 'ghost',
    disabled = false,
    onclick,
  }: {
    icon: IconName
    label: string
    variant?: 'ghost' | 'primary' | 'danger'
    disabled?: boolean
    onclick?: () => void
  } = $props()
</script>

<button
  class="pwa-ibtn"
  class:pwa-ibtn-primary={variant === 'primary'}
  class:pwa-ibtn-danger={variant === 'danger'}
  type="button"
  aria-label={label}
  title={label}
  {disabled}
  onclick={onclick}
>
  <Icon name={icon} size={18} />
</button>
