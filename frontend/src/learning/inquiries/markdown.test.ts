import { expect, test } from 'vitest'
import { renderMarkdown } from './markdown'

test('markdown is rendered', () => {
  expect(renderMarkdown('**heat**')).toBe('<p><strong>heat</strong></p>\n')
})

test('unsafe content is not rendered', () => {
  expect(renderMarkdown('<script>alert(1)</script>')).not.toContain('<script>')
  expect(renderMarkdown('[link](javascript:alert(1))')).not.toContain('<a')
  expect(renderMarkdown('![image](https://example.com/track.png)')).not.toContain('<img')
})
