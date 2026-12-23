// Frontend install selection: on the Linux package route the plugin's own
// downloadAndInstall is never called and the Rust package command runs instead;
// on the plugin route (AppImage, Windows, macOS) the plugin flow stays unchanged.

import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { Update } from '@tauri-apps/plugin-updater'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))

import { downloadAndInstall } from './plugin'
import { INSTALLING_MARKER } from './state'

beforeEach(() => {
  resetTauriMock()
})

/** A plugin Update whose downloadAndInstall is a spy. */
function pluginUpdate(onInstall?: () => Promise<void>): { update: Update; spy: ReturnType<typeof vi.fn> } {
  const spy = vi.fn(onInstall ?? (async () => {}))
  return { update: { version: '0.2.0', downloadAndInstall: spy } as unknown as Update, spy }
}

describe('the install selection', () => {
  it('uses the package command on Linux and never calls the plugin downloadAndInstall', async () => {
    setHandler('update_route', () => 'linux_package')
    setHandler('install_linux_package_update', () => 'updated')
    const { update, spy } = pluginUpdate()
    const progress = vi.fn()

    await downloadAndInstall(update, progress)

    expect(spy).not.toHaveBeenCalled()
    expect(handlerArgs('install_linux_package_update')).toEqual([{ version: '0.2.0' }])
    expect(progress).toHaveBeenCalledWith(INSTALLING_MARKER, null)
  })

  it('throws the typed refusal message so the notice draws it with a retry', async () => {
    setHandler('update_route', () => 'linux_package')
    setHandler('install_linux_package_update', () =>
      Promise.reject({
        kind: 'signature_rejected',
        message: 'The update signature could not be verified, so nothing was installed.',
      }),
    )
    const { update, spy } = pluginUpdate()

    await expect(downloadAndInstall(update, vi.fn())).rejects.toThrow(
      'The update signature could not be verified, so nothing was installed.',
    )
    expect(spy).not.toHaveBeenCalled()
  })

  it('keeps the plugin flow on the plugin route (AppImage, Windows and macOS)', async () => {
    setHandler('update_route', () => 'plugin')
    const { update, spy } = pluginUpdate()

    await downloadAndInstall(update, vi.fn())

    expect(spy).toHaveBeenCalledTimes(1)
    expect(handlerArgs('install_linux_package_update')).toHaveLength(0)
  })
})
