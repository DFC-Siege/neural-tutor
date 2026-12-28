import type { Point } from '../map/subject_map'

export type Box = { left: number; top: number; right: number; bottom: number }

export type PlacedName = {
  text: string
  font: string
  position: Point
  opacity: number
  underline: string | null
}

const edgeMargin = 6

export function createNameBox({ x, y }: Point, halfWidth: number, height: number): Box {
  return { left: x - halfWidth, top: y - height, right: x + halfWidth, bottom: y + height * 0.35 }
}

export function isFree(box: Box, takenBoxes: Box[]): boolean {
  return !takenBoxes.some(
    (taken) =>
      taken.left < box.right &&
      taken.right > box.left &&
      taken.top < box.bottom &&
      taken.bottom > box.top,
  )
}

export function isInside(box: Box, size: { width: number; height: number }): boolean {
  return (
    box.left > edgeMargin &&
    box.top > edgeMargin &&
    box.right < size.width - edgeMargin &&
    box.bottom < size.height - edgeMargin
  )
}

export function keepInside(
  { x, y }: Point,
  halfWidth: number,
  height: number,
  size: { width: number; height: number },
): Point {
  const margin = halfWidth + edgeMargin
  return {
    x: Math.max(margin, Math.min(size.width - margin, x)),
    y: Math.max(height + edgeMargin, Math.min(size.height - height, y)),
  }
}
