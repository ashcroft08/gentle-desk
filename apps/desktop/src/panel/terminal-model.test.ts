// The Terminal panel's pure rules (embedded-terminal T2): tab status mapping,
// close neighbour, base64 output decoding and the bounded pre-mount buffer.
import { describe, expect, it } from 'vitest'
import {
  MAX_PENDING_BYTES,
  activeAfterClose,
  appendPending,
  decodeBase64,
  newTerminalTab,
  statusFromExit,
  type PendingBuffer,
} from './terminal-model'

describe('the terminal tab model', () => {
  it('starts every tab out of the loading state with generation zero', () => {
    expect(newTerminalTab('terminal-1')).toEqual({
      id: 'terminal-1',
      status: 'starting',
      exitCode: null,
      error: null,
      generation: 0,
    })
  })

  it('maps an exit notice to exited or failed honestly', () => {
    expect(statusFromExit(0, null)).toBe('exited')
    expect(statusFromExit(2, null)).toBe('failed')
    expect(statusFromExit(null, 'shell gone')).toBe('failed')
    expect(statusFromExit(null, null)).toBe('failed')
  })

  it('lands on the next neighbour, then the previous one, then none when a tab closes', () => {
    const tabs = [newTerminalTab('a'), newTerminalTab('b'), newTerminalTab('c')]
    expect(activeAfterClose(tabs, 1)).toBe('c')
    expect(activeAfterClose(tabs, 2)).toBe('b')
    expect(activeAfterClose([newTerminalTab('solo')], 0)).toBeNull()
  })

  it('decodes base64 output into the original bytes and tolerates bad input', () => {
    const bytes = decodeBase64('aGk=')
    expect(Array.from(bytes)).toEqual([104, 105])
    expect(decodeBase64('!!not base64!!').byteLength).toBe(0)
  })

  it('keeps buffered output bounded by dropping the oldest chunks', () => {
    const buffer: PendingBuffer = { chunks: [], bytes: 0 }
    appendPending(buffer, new Uint8Array([1, 2, 3, 4, 5]), 8)
    appendPending(buffer, new Uint8Array([6, 7, 8, 9, 10]), 8)
    expect(buffer.bytes).toBe(5)
    expect(buffer.chunks.map((chunk) => Array.from(chunk))).toEqual([[6, 7, 8, 9, 10]])
    const huge = new Uint8Array(MAX_PENDING_BYTES + 3).fill(7)
    appendPending(buffer, huge)
    expect(buffer.bytes).toBe(MAX_PENDING_BYTES)
    expect(buffer.chunks[0].byteLength).toBe(MAX_PENDING_BYTES)
  })
})
