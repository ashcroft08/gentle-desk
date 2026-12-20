// What the custom context menu acts on: the selected text or the editable
// field under the pointer. Replaces WebView2's native menu, so Inspect / Print /
// "copy link to highlight" never appear in the app.

import { copyToClipboard } from '../copy-feedback/copy'
import type { MenuActionId } from './copy'

export type EditableTarget = HTMLInputElement | HTMLTextAreaElement | HTMLElement

export type MenuState = {
  x: number
  y: number
  editable: EditableTarget | null
  start: number | null
  end: number | null
  text: string
  link: string | null
}

const NON_TEXT_INPUTS = new Set([
  'checkbox',
  'radio',
  'range',
  'color',
  'file',
  'submit',
  'button',
  'image',
  'hidden',
])

export function editableTargetOf(target: EventTarget | null): EditableTarget | null {
  if (!(target instanceof Element)) return null
  const input = target.closest('textarea, input, [contenteditable="true"]')
  if (input === null) return null
  if (input instanceof HTMLTextAreaElement) return input.disabled ? null : input
  if (input instanceof HTMLInputElement) {
    if (input.disabled || NON_TEXT_INPUTS.has(input.type)) return null
    return input
  }
  return (input as HTMLElement).isContentEditable ? (input as HTMLElement) : null
}

export function isReadOnly(el: EditableTarget): boolean {
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
    return el.readOnly || el.disabled
  }
  return !el.isContentEditable
}

function editableSelection(el: EditableTarget): { start: number | null; end: number | null; text: string } {
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
    const start = el.selectionStart ?? 0
    const end = el.selectionEnd ?? start
    return { start, end, text: el.value.slice(start, end) }
  }
  const selection = typeof window === 'undefined' ? null : window.getSelection()
  return { start: null, end: null, text: selection?.toString() ?? '' }
}

function httpLinkOf(target: EventTarget | null): string | null {
  if (!(target instanceof Element)) return null
  const anchor = target.closest('a[href]')
  if (!(anchor instanceof HTMLAnchorElement)) return null
  return /^https?:\/\//i.test(anchor.href) ? anchor.href : null
}

/** Builds the menu state for a contextmenu event, or null when nothing applies. */
export function menuAt(event: MouseEvent): MenuState | null {
  const editable = editableTargetOf(event.target)
  if (editable !== null) {
    const selection = editableSelection(editable)
    return { x: event.clientX, y: event.clientY, editable, ...selection, link: null }
  }
  const selection = typeof window === 'undefined' ? null : window.getSelection()
  const text = selection?.toString() ?? ''
  const link = httpLinkOf(event.target)
  if (text === '' && link === null) return null
  return { x: event.clientX, y: event.clientY, editable: null, start: null, end: null, text, link }
}

export function menuActionIds(state: MenuState, readOnly: boolean): MenuActionId[] {
  if (state.editable !== null) {
    const ids: MenuActionId[] = []
    if (!readOnly && state.text !== '') ids.push('cut')
    if (state.text !== '') ids.push('copy')
    if (!readOnly) ids.push('paste')
    ids.push('selectAll')
    return ids
  }
  const ids: MenuActionId[] = []
  if (state.text !== '') ids.push('copy')
  if (state.link !== null) ids.push('copyLink')
  return ids
}

function setInputValue(el: HTMLInputElement | HTMLTextAreaElement, value: string): void {
  const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype
  const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set
  if (setter !== undefined) setter.call(el, value)
  else el.value = value
  el.dispatchEvent(new Event('input', { bubbles: true }))
}

function replaceEditableRange(
  el: EditableTarget,
  start: number | null,
  end: number | null,
  text: string,
): void {
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
    const from = Math.min(Math.max(start ?? el.selectionStart ?? 0, 0), el.value.length)
    const to = Math.min(Math.max(end ?? el.selectionEnd ?? from, from), el.value.length)
    el.focus()
    setInputValue(el, el.value.slice(0, from) + text + el.value.slice(to))
    const caret = from + text.length
    el.setSelectionRange(caret, caret)
    return
  }
  el.focus()
  if (typeof document.execCommand === 'function') {
    if (text !== '') document.execCommand('insertText', false, text)
    else document.execCommand('delete')
  }
}

export async function copySelection(state: MenuState): Promise<boolean> {
  if (state.text === '') return false
  return copyToClipboard(state.text)
}

export async function cutSelection(state: MenuState): Promise<boolean> {
  if (state.editable === null || state.text === '' || isReadOnly(state.editable)) return false
  if (!(await copyToClipboard(state.text))) return false
  replaceEditableRange(state.editable, state.start, state.end, '')
  return true
}

export async function pasteInto(state: MenuState): Promise<boolean> {
  if (state.editable === null || isReadOnly(state.editable)) return false
  const clipboard = typeof navigator === 'undefined' ? undefined : navigator.clipboard
  if (typeof clipboard?.readText !== 'function') return false
  try {
    const text = await clipboard.readText()
    replaceEditableRange(state.editable, state.start, state.end, text)
    return true
  } catch {
    return false
  }
}

export function selectAllIn(state: MenuState): boolean {
  const el = state.editable
  if (el === null) return false
  el.focus()
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
    el.select()
    return true
  }
  return typeof document.execCommand === 'function' && document.execCommand('selectAll')
}

export async function copyLink(state: MenuState): Promise<boolean> {
  if (state.link === null) return false
  return copyToClipboard(state.link)
}

export function shortcutFor(id: MenuActionId, mac: boolean): string {
  const mod = mac ? '⌘' : 'Ctrl+'
  if (id === 'copy') return `${mod}C`
  if (id === 'cut') return `${mod}X`
  if (id === 'paste') return `${mod}V`
  if (id === 'selectAll') return `${mod}A`
  return ''
}
