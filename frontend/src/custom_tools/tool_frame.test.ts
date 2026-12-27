import { expect, test } from 'vitest'
import { createFrameDocument, parseFrameMessage } from './tool_frame'

test('code cannot end the script it is stored in', () => {
  const code = "root.innerHTML = '</script><script>$& $1'"
  const frameDocument = createFrameDocument(code, [{ name: 'count', value: '<!--' }], {})
  const content = /type="application\/json">([^<]*)<\/script>/.exec(frameDocument)?.[1] ?? ''
  expect(JSON.parse(content)).toEqual({ code, inputs: { count: '<!--' }, theme: {} })
})

test('only known messages of a tool are accepted', () => {
  expect(parseFrameMessage({ kind: 'started' })).toEqual({ kind: 'started' })
  expect(parseFrameMessage({ kind: 'resized', height: 99.5 })).toEqual({
    kind: 'resized',
    height: 100,
  })
  expect(parseFrameMessage({ kind: 'crashed', message: 'x' })).toEqual({
    kind: 'crashed',
    message: 'x',
  })
  for (const data of [null, 'started', {}, { kind: 'resized', height: '1px' }, { kind: 'open' }]) {
    expect(parseFrameMessage(data)).toBeUndefined()
  }
})

test('a tool cannot become endlessly high', () => {
  expect(parseFrameMessage({ kind: 'resized', height: 1e9 })).toEqual({
    kind: 'resized',
    height: 1200,
  })
})
