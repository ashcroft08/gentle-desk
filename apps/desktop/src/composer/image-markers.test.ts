// The composer's [img#N] marker rules as plain data (S1): where a new marker
// goes in the draft and how removing an image removes and renumbers its marker.
// Literal [img#N] text typed by the person is part of the same token language;
// only exact `[img#<positive integer>]` tokens are ever touched.

import { describe, expect, it } from 'vitest'
import { insertMarker, insertMarkers, removeMarker } from './image-markers'
import { reconcileEditedMarkers } from './marker-edit'

describe('insertMarker', () => {
  it('inserts [img#N] at the caret without adding spaces', () => {
    expect(insertMarker('hola mundo', 5, 5, 1)).toBe('hola [img#1]mundo')
    expect(insertMarker('hola mundo', 4, 4, 2)).toBe('hola[img#2] mundo')
  })

  it('replaces the selected text when start < end', () => {
    expect(insertMarker('guardar viejo aquí', 8, 13, 3)).toBe('guardar [img#3] aquí')
  })

  it('appends at the end when no caret or selection is given', () => {
    expect(insertMarker('hola', null, null, 2)).toBe('hola[img#2]')
    expect(insertMarker('', null, null, 1)).toBe('[img#1]')
  })

  it('clamps a caret outside the text to its ends', () => {
    expect(insertMarker('abc', -4, -4, 1)).toBe('[img#1]abc')
    expect(insertMarker('abc', 99, 99, 2)).toBe('abc[img#2]')
  })
})

describe('insertMarkers', () => {
  it('inserts several markers in order, advancing the caret after each one', () => {
    expect(insertMarkers('hola mundo', 5, 11, [1, 2])).toEqual({
      text: 'hola [img#1][img#2]',
      caret: 5 + '[img#1]'.length + '[img#2]'.length,
    })
  })

  it('appends every marker when no caret is given', () => {
    expect(insertMarkers('hola', null, null, [1, 2])).toEqual({
      text: 'hola[img#1][img#2]',
      caret: null,
    })
  })
})

describe('removeMarker', () => {
  it('removes the exact token and renumbers later markers down by one', () => {
    expect(removeMarker('A[img#1]B[img#2]C[img#3]D', 1)).toBe('AB[img#1]C[img#2]D')
    expect(removeMarker('A[img#1]B[img#2]C[img#3]D', 2)).toBe('A[img#1]BC[img#2]D')
  })

  it('leaves markers before the removed image alone', () => {
    expect(removeMarker('A[img#1]B[img#2]C[img#3]D', 3)).toBe('A[img#1]B[img#2]CD')
  })

  it('handles [img#10] as a marker of index ten, not one', () => {
    expect(removeMarker('x[img#10]y', 1)).toBe('x[img#9]y')
    expect(removeMarker('x[img#10]y', 10)).toBe('xy')
  })

  it('leaves unrelated text and malformed tokens untouched', () => {
    expect(removeMarker('keep [img#] [img#0] [img#01] [img#x]', 1)).toBe(
      'keep [img#] [img#0] [img#01] [img#x]',
    )
    expect(removeMarker('keep [img#] [img#1] [img#10] end', 1)).toBe('keep [img#]  [img#9] end')
  })

  it('still renumbers later markers when the removed marker is absent', () => {
    expect(removeMarker('x[img#2]y[img#3]z', 1)).toBe('x[img#1]y[img#2]z')
    expect(removeMarker('plain text', 1)).toBe('plain text')
  })
})

describe('reconcileEditedMarkers', () => {
  it('removes the damaged marker and renumbers later markers when part is erased', () => {
    expect(reconcileEditedMarkers('A[img#1]B[img#2]C', 'A[img#B[img#2]C', 2)).toEqual({
      text: 'AB[img#1]C',
      removed: [1],
    })
    expect(reconcileEditedMarkers('A[img#1]B[img#2]C', 'A[img#1B[img#2]C', 2)).toEqual({
      text: 'AB[img#1]C',
      removed: [1],
    })
  })

  it('removes the whole marker when the entire token is deleted', () => {
    expect(reconcileEditedMarkers('hola[img#2]mundo', 'holamundo', 2)).toEqual({
      text: 'holamundo',
      removed: [2],
    })
  })

  it('drops a marker when text is typed inside it', () => {
    expect(reconcileEditedMarkers('A[img#1]B', 'A[imgx#1]B', 1)).toEqual({
      text: 'AB',
      removed: [1],
    })
  })

  it('strips only the surviving marker remnant when a selection spans it', () => {
    expect(reconcileEditedMarkers('x[img#1]y', 'Z#1]y', 1)).toEqual({
      text: 'Zy',
      removed: [1],
    })
    expect(reconcileEditedMarkers('x[img#1]y', 'x[img#Z', 1)).toEqual({
      text: 'xZ',
      removed: [1],
    })
  })

  it('keeps images whose marker was already absent before the edit', () => {
    expect(reconcileEditedMarkers('plain text', 'plain more', 2)).toEqual({
      text: 'plain more',
      removed: [],
    })
  })

  it('leaves edits outside a marker untouched', () => {
    expect(reconcileEditedMarkers('A[img#1]B', 'A[img#1]B!', 1)).toEqual({
      text: 'A[img#1]B!',
      removed: [],
    })
  })

  it('detaches several images when one deletion covers several markers', () => {
    expect(reconcileEditedMarkers('A[img#1]B[img#2]C', 'AC', 2)).toEqual({
      text: 'AC',
      removed: [1, 2],
    })
  })
})
