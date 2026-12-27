import { expect, test } from 'vitest'
import { compareCode } from '../../administration/tools/code_difference'

test('only the changed lines are marked', () => {
  const difference = compareCode('start()\nred()\nend()', 'start()\nblue()\nwait()\nend()')
  expect(difference).toEqual([
    { change: 'same', text: 'start()' },
    { change: 'removed', text: 'red()' },
    { change: 'added', text: 'blue()' },
    { change: 'added', text: 'wait()' },
    { change: 'same', text: 'end()' },
  ])
})

test('equal and very long code is compared quickly', () => {
  const longCode = Array.from({ length: 20_000 }, (_, index) => `line(${index})`).join('\n')
  expect(compareCode(longCode, longCode).every(({ change }) => change === 'same')).toBe(true)
  const otherCode = longCode.replaceAll('line', 'other')
  expect(compareCode(longCode, otherCode)).toHaveLength(40_000)
})
