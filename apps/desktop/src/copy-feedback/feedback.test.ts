// One copy button's feedback, with no button and no timer of its own per
// component: a copy that landed says so, a copy that was refused says that, and
// both return to silence by themselves after COPY_FEEDBACK_MS. The wait is driven
// with fake timers, so "returns by itself" is observed and not assumed.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { COPY_FEEDBACK_MS } from './copy'
import { createCopyFeedback } from './feedback.svelte'

afterEach(() => {
  vi.useRealTimers()
})

describe('one copy button’s feedback', () => {
  it('hands the text to the write, says it copied, and returns to silence', async () => {
    vi.useFakeTimers()
    const texts: string[] = []
    const feedback = createCopyFeedback(async (text) => {
      texts.push(text)
      return true
    })

    await feedback.run('the exact line')

    expect(texts).toEqual(['the exact line'])
    expect(feedback.state).toBe('copied')
    await vi.advanceTimersByTimeAsync(COPY_FEEDBACK_MS - 1)
    expect(feedback.state).toBe('copied')
    await vi.advanceTimersByTimeAsync(1)
    expect(feedback.state).toBe('idle')
  })

  it('says a refused copy, and returns the same way', async () => {
    vi.useFakeTimers()
    const feedback = createCopyFeedback(async () => false)

    await feedback.run('the exact line')

    expect(feedback.state).toBe('failed')
    await vi.advanceTimersByTimeAsync(COPY_FEEDBACK_MS)
    expect(feedback.state).toBe('idle')
  })

  it('gives the second copy its own whole word', async () => {
    vi.useFakeTimers()
    const feedback = createCopyFeedback(async () => true)

    await feedback.run('one')
    await vi.advanceTimersByTimeAsync(COPY_FEEDBACK_MS - 500)
    await feedback.run('two')
    await vi.advanceTimersByTimeAsync(COPY_FEEDBACK_MS - 1)

    // The first copy's deadline did not take the second copy's word away.
    expect(feedback.state).toBe('copied')
    await vi.advanceTimersByTimeAsync(1)
    expect(feedback.state).toBe('idle')
  })

  it('leaves no timer behind when its button goes away', async () => {
    vi.useFakeTimers()
    const feedback = createCopyFeedback(async () => true)

    await feedback.run('one')
    expect(vi.getTimerCount()).toBe(1)

    feedback.dispose()
    expect(vi.getTimerCount()).toBe(0)
  })
})
