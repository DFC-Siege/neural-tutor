import { locatePassage, type Passage, type TextRange } from './text_range'

export type AnnotationKind = 'bookmark' | 'note'

export type Annotation = { kind: AnnotationKind; id: string }

export type PassageMark = Passage & Annotation

export function describeMarkId(kind: AnnotationKind, id: string): string {
  return `${kind}-${id}`
}

export function findAnnotationsAround(mark: HTMLElement): Annotation[] {
  const { kind, annotationId } = mark.dataset
  const outerMark = mark.parentElement?.closest('mark')
  const outerAnnotations = outerMark ? findAnnotationsAround(outerMark) : []
  return (kind === 'bookmark' || kind === 'note') && annotationId !== undefined
    ? [{ kind, id: annotationId }, ...outerAnnotations]
    : outerAnnotations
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

export function markPassages(container: HTMLElement, marks: PassageMark[]) {
  for (const mark of marks) {
    markPassage(container, mark)
  }
}

function measureTextBefore(container: HTMLElement, node: Node, offset: number): number {
  const range = document.createRange()
  range.selectNodeContents(container)
  range.setEnd(node, offset)
  return range.toString().length
}

function markPassage(container: HTMLElement, passage: PassageMark) {
  const range = locatePassage(container.textContent ?? '', passage)
  if (range === undefined) {
    return
  }
  let position = 0
  let isFirstMark = true
  for (const textNode of findTextNodes(container)) {
    const start = Math.max(range.start_position - position, 0)
    const end = Math.min(range.end_position - position, textNode.length)
    position += textNode.length
    if (start >= end || isLayoutWhitespace(textNode)) {
      continue
    }
    const mark = document.createElement('mark')
    mark.dataset.kind = passage.kind
    mark.dataset.annotationId = passage.id
    if (isFirstMark) {
      mark.id = describeMarkId(passage.kind, passage.id)
      mark.tabIndex = 0
      mark.role = 'button'
      isFirstMark = false
    }
    const markedText = document.createRange()
    markedText.setStart(textNode, start)
    markedText.setEnd(textNode, end)
    markedText.surroundContents(mark)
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
