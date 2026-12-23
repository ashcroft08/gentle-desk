// The Linux package install path and the route that selects it: a Linux
// install that is not an AppImage updates through the Rust command, while
// Windows, macOS and the AppImage keep the updater plugin untouched.

import { beforeEach, describe, expect, it, vi } from 'vitest'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))

import { currentUpdateRoute, installLinuxPackage, selectUpdateRoute } from './install'

beforeEach(() => {
  resetTauriMock()
})

describe('the update route', () => {
  it('picks the package command on Linux when the app is not an AppImage', () => {
    expect(selectUpdateRoute({ os: 'linux', appimage: false })).toBe('linux-package')
  })

  it('keeps the plugin on an AppImage, Windows and macOS', () => {
    expect(selectUpdateRoute({ os: 'linux', appimage: true })).toBe('plugin')
    expect(selectUpdateRoute({ os: 'windows', appimage: false })).toBe('plugin')
    expect(selectUpdateRoute({ os: 'macos', appimage: false })).toBe('plugin')
  })

  it('asks the shell for the route and maps it', async () => {
    setHandler('update_route', () => 'linux_package')
    expect(await currentUpdateRoute()).toBe('linux-package')

    setHandler('update_route', () => 'plugin')
    expect(await currentUpdateRoute()).toBe('plugin')
  })

  it('falls back to the plugin when the route command cannot answer', async () => {
    expect(await currentUpdateRoute()).toBe('plugin')
  })
})

describe('the Linux package install command', () => {
  it('sends the version and reports an updated install', async () => {
    setHandler('install_linux_package_update', () => 'updated')

    expect(await installLinuxPackage('0.2.0')).toEqual({ ok: true })
    expect(handlerArgs('install_linux_package_update')).toEqual([{ version: '0.2.0' }])
  })

  it('carries the typed refusal as data', async () => {
    setHandler('install_linux_package_update', () =>
      Promise.reject({
        kind: 'signature_rejected',
        message: 'The update signature could not be verified, so nothing was installed.',
      }),
    )

    expect(await installLinuxPackage('0.2.0')).toEqual({
      ok: false,
      kind: 'signature_rejected',
      message: 'The update signature could not be verified, so nothing was installed.',
    })
  })
})
