// The Packages section's words (pi packages installed through gentle-shell).
import type { LanguageView } from '../contract/bindings'

export interface PackagesCopy {
  label: string
  placeholder: string
  install: string
  submitHint: string
  example: string
  running: string
  clear: string
}

const ENGLISH: PackagesCopy = {
  label: 'Package command',
  placeholder: 'pi install npm:@scope/package',
  install: 'Install',
  submitHint: 'Press Enter or Install. The leading pi is replaced with gentle-shell.',
  example: 'Example: pi install npm:pi-usage-sources',
  running: 'A command is running; wait or stop it before starting another.',
  clear: 'Clear output',
}

const SPANISH: PackagesCopy = {
  label: 'Comando de paquete',
  placeholder: 'pi install npm:@scope/package',
  install: 'Instalar',
  submitHint: 'Presiona Enter o Instalar. El pi inicial se reemplaza por gentle-shell.',
  example: 'Ejemplo: pi install npm:pi-usage-sources',
  running: 'Hay un comando en curso; espera o detenlo antes de iniciar otro.',
  clear: 'Limpiar salida',
}

export function packagesCopy(language: LanguageView): PackagesCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
