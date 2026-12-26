import { katex as formulaPlugin } from '@mdit/plugin-katex'
import 'katex/contrib/mhchem'
import 'katex/dist/katex.min.css'
import MarkdownIt from 'markdown-it'

const markdownRenderer = new MarkdownIt({ html: false, linkify: false })
  .disable('image')
  .use(formulaPlugin, { output: 'html', throwOnError: false, maxSize: 20 })

markdownRenderer.inline.ruler.push('line_break_tag', (state, isSilent) => {
  const tag = /^<br\s*\/?>/i.exec(state.src.slice(state.pos))?.[0]
  if (tag === undefined) {
    return false
  }
  if (!isSilent) {
    state.push('hardbreak', 'br', 0)
  }
  state.pos += tag.length
  return true
})

for (const ruleName of ['math_inline', 'math_block']) {
  const renderFormula = markdownRenderer.renderer.rules[ruleName]
  markdownRenderer.renderer.rules[ruleName] = (tokens, index, ...context) => {
    const label = markdownRenderer.utils.escapeHtml(tokens[index]?.content.trim() ?? '')
    const formula = renderFormula?.(tokens, index, ...context) ?? ''
    return `<span role="math" aria-label="${label}">${formula}</span>`
  }
}

export function renderMarkdown(markdown: string): string {
  return markdownRenderer.render(markdown)
}

export function renderInlineMarkdown(markdown: string): string {
  return markdownRenderer.renderInline(markdown)
}
