import { katex as formulaPlugin } from '@mdit/plugin-katex'
import 'katex/contrib/mhchem'
import 'katex/dist/katex.min.css'
import MarkdownIt from 'markdown-it'

const markdownRenderer = new MarkdownIt({ html: false, linkify: false })
  .disable('image')
  .use(formulaPlugin, { output: 'html', throwOnError: false })

export function renderMarkdown(markdown: string): string {
  return markdownRenderer.render(markdown)
}

export function renderInlineMarkdown(markdown: string): string {
  return markdownRenderer.renderInline(markdown)
}
