// The install path selection and the Linux package command wrapper: Windows,
// macOS and an AppImage keep the updater plugin (`plugin.ts`); a Linux machine
// installed from .rpm/.deb calls the Rust command instead, because the plugin
// cannot install the AppImage artifact over a package install.

import { commands, type LinuxPackageInstallErrorView as LinuxPackageError } from '../contract/bindings'

/** Which install mechanism this run uses. */
export type UpdateRoute = 'plugin' | 'linux-package'

/** The facts the route rule depends on. */
export type UpdateTarget = {
  os: string
  appimage: boolean
}

/** Selection rule: the package command only on Linux when APPIMAGE is unset. */
export function selectUpdateRoute(target: UpdateTarget): UpdateRoute {
  if (target.os === 'linux' && !target.appimage) return 'linux-package'
  return 'plugin'
}

/** Asks the shell for this run's route; falls back to the plugin if it cannot ask. */
export async function currentUpdateRoute(): Promise<UpdateRoute> {
  try {
    const route = await commands.updateRoute()
    return route === 'linux_package' ? 'linux-package' : 'plugin'
  } catch {
    return 'plugin'
  }
}

/** The result of the Linux package install command as plain data. */
export type LinuxInstallOutcome =
  | { ok: true }
  | { ok: false; kind: LinuxPackageError['kind']; message: string }

/** Installs the release's .rpm/.deb through the Rust command. */
export async function installLinuxPackage(version: string): Promise<LinuxInstallOutcome> {
  try {
    const answer = await commands.installLinuxPackageUpdate(version)
    if (answer.status === 'ok') return { ok: true }
    return { ok: false, kind: answer.error.kind, message: answer.error.message }
  } catch (error) {
    return {
      ok: false,
      kind: 'install_failed',
      message: error instanceof Error ? error.message : String(error),
    }
  }
}
