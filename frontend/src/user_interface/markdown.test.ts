import { expect, test } from 'vitest'
import { renderInlineMarkdown, renderMarkdown } from './markdown'

test('markdown is rendered', () => {
  expect(renderMarkdown('**heat**')).toBe('<p><strong>heat</strong></p>\n')
})

test('line break tags break the line and nothing else', () => {
  expect(renderMarkdown('| a |\n| - |\n| い<br>え<BR/>う |')).toContain(
    '<td>い<br>\nえ<br>\nう</td>',
  )
  expect(renderInlineMarkdown('`<br>` <br onclick="a()">')).not.toContain('<br')
})

test('unsafe content is not rendered', () => {
  expect(renderMarkdown('<script>alert(1)</script>')).not.toContain('<script>')
  expect(renderMarkdown('[link](javascript:alert(1))')).not.toContain('<a')
  expect(renderMarkdown('![image](https://example.com/track.png)')).not.toContain('<img')
})

test('formulas and chemical equations are rendered', () => {
  expect(renderMarkdown('$E = mc^2$')).toContain('class="katex"')
  expect(renderMarkdown('$\\ce{2H2 + O2 -> 2H2O}$')).not.toContain('katex-error')
  expect(renderMarkdown('It costs $5 or $6.')).not.toContain('katex')
})

test('formulas can be read aloud', () => {
  expect(renderInlineMarkdown('$a < "b"$')).toContain('aria-label="a &lt; &quot;b&quot;"')
})
