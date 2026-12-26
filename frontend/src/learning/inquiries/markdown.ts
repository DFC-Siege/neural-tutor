import MarkdownIt from 'markdown-it'

const markdownRenderer = new MarkdownIt({ html: false, linkify: false }).disable('image')

export function renderMarkdown(markdown: string): string {
  return markdownRenderer.render(markdown)
}
