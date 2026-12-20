// The Terminal panel's pure rules (embedded-terminal T2): tab status mapping,
// close neighbour, base64 output decoding and the bounded pre-mount buffer.
export type TerminalStatus = 'starting' | 'running' | 'exited' | 'failed'

export interface TerminalTab {
  id: string
  status: TerminalStatus
  exitCode: number | null
  error: string | null
  generation: number
}

export interface PendingBuffer {
  chunks: Uint8Array[]
  bytes: number
}

export const DEFAULT_COLS = 80
export const DEFAULT_ROWS = 24
export const MAX_PENDING_BYTES = 256 * 1024

export function newTerminalTab(id: string): TerminalTab {
  return { id, status: 'starting', exitCode: null, error: null, generation: 0 }
}

export function statusFromExit(exitCode: number | null, error: string | null): TerminalStatus {
  if (error !== null) return 'failed'
  return exitCode === 0 ? 'exited' : 'failed'
}

export function activeAfterClose(tabs: readonly TerminalTab[], index: number): string | null {
  return tabs[index + 1]?.id ?? tabs[index - 1]?.id ?? null
}

export function decodeBase64(text: string): Uint8Array {
  try {
    const binary = atob(text)
    const bytes = new Uint8Array(binary.length)
    for (let index = 0; index < binary.length; index++) bytes[index] = binary.charCodeAt(index)
    return bytes
  } catch {
    return new Uint8Array(0)
  }
}

export function appendPending(
  buffer: PendingBuffer,
  chunk: Uint8Array,
  limit: number = MAX_PENDING_BYTES,
): void {
  buffer.chunks.push(chunk)
  buffer.bytes += chunk.byteLength
  while (buffer.bytes > limit && buffer.chunks.length > 1) {
    buffer.bytes -= buffer.chunks.shift()!.byteLength
  }
  if (buffer.bytes > limit && buffer.chunks.length === 1) {
    const trimmed = buffer.chunks[0].slice(buffer.chunks[0].byteLength - limit)
    buffer.chunks[0] = trimmed
    buffer.bytes = trimmed.byteLength
  }
}
