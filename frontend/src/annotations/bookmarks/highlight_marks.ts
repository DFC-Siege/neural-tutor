import type { Bookmark } from './bookmark'
import type { TextRange } from './text_range'

export function describeMarkId(bookmarkId: string): string {
  return `bookmark-${bookmarkId}`
}

export function readSelectedRange(container: HTMLElement): TextRange | undefined {
  const selection = window.getSelection()
  if (selection === null || selection.rangeCount === 0 || selection.isCollapsed) {
    return undefined
  }
  const { startContainer, startOffset, endContainer, endOffset } = selection.getRangeAt(0)
  if (!container.contains(startContainer)) {
    return undefined
  }
  return {
    start_position: measureTextBefore(container, startContainer, startOffset),
    end_position: container.contains(endContainer)
      ? measureTextBefore(container, endContainer, endOffset)
      : (container.textContent?.length ?? 0),
  }
}

export function markBookmarks(container: HTMLElement, bookmarks: Bookmark[]) {
  for (const bookmark of bookmarks) {
    markBookmark(container, bookmark)
  }
}

function measureTextBefore(container: HTMLElement, node: Node, offset: number): number {
  const range = document.createRange()
  range.selectNodeContents(container)
  range.setEnd(node, offset)
  return range.toString().length
}

function markBookmark(container: HTMLElement, bookmark: Bookmark) {
  let position = 0
  let isFirstMark = true
  for (const textNode of findTextNodes(container)) {
    const start = Math.max(bookmark.start_position - position, 0)
    const end = Math.min(bookmark.end_position - position, textNode.length)
    position += textNode.length
    if (start >= end || isLayoutWhitespace(textNode)) {
      continue
    }
    const mark = document.createElement('mark')
    mark.dataset.bookmarkId = bookmark.id
    if (isFirstMark) {
      mark.id = describeMarkId(bookmark.id)
      mark.tabIndex = 0
      mark.role = 'button'
      isFirstMark = false
    }
    const range = document.createRange()
    range.setStart(textNode, start)
    range.setEnd(textNode, end)
    range.surroundContents(mark)
  }
}

function findTextNodes(container: HTMLElement): Text[] {
  const walker = document.createTreeWalker(container, NodeFilter.SHOW_TEXT)
  const textNodes: Text[] = []
  while (walker.nextNode()) {
    textNodes.push(walker.currentNode as Text)
  }
  return textNodes
}

function isLayoutWhitespace({ data }: Text): boolean {
  return data.trim() === '' && data.includes('\n')
}
