<script lang="ts">
  // The child's own profile apply confirmation, drawn verbatim and without its
  // token (pwa-parity S11, T13c). Accept sends profileConfirm for the chat; Cancel
  // hides it locally and sends nothing.
  import type { PhoneProfileApplyConfirmationView as Confirmation } from '../../../src/phone/contract'
  import type { ProfileScreenCopy } from './copy'

  let {
    confirmation,
    copy,
    disabled,
    onConfirm,
    onCancel,
  }: {
    confirmation: Confirmation
    copy: ProfileScreenCopy
    disabled: boolean
    onConfirm: (shown: Confirmation) => void
    onCancel: (shown: Confirmation) => void
  } = $props()
</script>

<div class="pwa-profile-confirm" role="alertdialog" aria-label={confirmation.title}>
  <p class="pwa-profile-confirm-title">{confirmation.title}</p>
  <p class="pwa-profile-confirm-msg">{confirmation.message}</p>
  <p class="pwa-profile-quiet">{copy.apply.confirmNote}</p>
  <div class="pwa-profile-confirm-row">
    <button
      class="pwa-profile-btn pwa-profile-primary"
      type="button"
      disabled={disabled}
      onclick={() => onConfirm(confirmation)}
    >
      {copy.apply.confirmAccept}
    </button>
    <button
      class="pwa-profile-btn pwa-profile-quietbtn"
      type="button"
      disabled={disabled}
      onclick={() => onCancel(confirmation)}
    >
      {copy.apply.confirmCancel}
    </button>
  </div>
</div>
