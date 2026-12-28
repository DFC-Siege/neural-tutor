import type { CloudSubject, Point } from '../map/subject_map'

export type PointerHandlers = {
  findSubject: (point: Point) => CloudSubject | null
  hover: (point: Point | null) => void
  press: (point: Point) => void
  drag: (subject: CloudSubject, point: Point) => void
  release: () => void
  pan: (x: number, y: number) => void
  zoom: (point: Point, factor: number) => void
}

const clickTolerance = 5
const wheelStrength = 0.0016

export function controlWithPointer(canvas: HTMLCanvasElement, handlers: PointerHandlers) {
  const pointers = new Map<number, Point>()
  let movedDistance = 0
  let pressedSubject: CloudSubject | null = null

  function locate(event: MouseEvent): Point {
    const bounds = canvas.getBoundingClientRect()
    return { x: event.clientX - bounds.left, y: event.clientY - bounds.top }
  }

  function start(event: PointerEvent) {
    if (event.button !== 0) {
      return
    }
    canvas.setPointerCapture(event.pointerId)
    pointers.set(event.pointerId, locate(event))
    if (pointers.size === 1) {
      movedDistance = 0
      pressedSubject = handlers.findSubject(locate(event))
    } else {
      movedDistance = Infinity
      stopDragging()
    }
  }

  function move(event: PointerEvent) {
    const previous = pointers.get(event.pointerId)
    const current = locate(event)
    if (previous === undefined) {
      handlers.hover(event.pointerType === 'mouse' ? current : null)
      return
    }
    const other = [...pointers].find(([id]) => id !== event.pointerId)?.[1]
    pointers.set(event.pointerId, current)
    if (other !== undefined) {
      pinch(previous, current, other)
      return
    }
    movedDistance += Math.hypot(current.x - previous.x, current.y - previous.y)
    if (movedDistance <= clickTolerance) {
      return
    }
    if (pressedSubject === null) {
      handlers.pan(current.x - previous.x, current.y - previous.y)
    } else {
      handlers.drag(pressedSubject, current)
    }
  }

  function pinch(previous: Point, current: Point, other: Point) {
    const previousGap = Math.hypot(previous.x - other.x, previous.y - other.y)
    const gap = Math.hypot(current.x - other.x, current.y - other.y)
    const middle = { x: (current.x + other.x) / 2, y: (current.y + other.y) / 2 }
    handlers.pan((current.x - previous.x) / 2, (current.y - previous.y) / 2)
    if (previousGap > 0 && gap > 0) {
      handlers.zoom(middle, gap / previousGap)
    }
  }

  function end(event: PointerEvent) {
    const wasPressed = pointers.delete(event.pointerId)
    if (wasPressed && movedDistance <= clickTolerance && event.type === 'pointerup') {
      handlers.press(locate(event))
    }
    stopDragging()
  }

  function stopDragging() {
    if (pressedSubject !== null) {
      pressedSubject = null
      handlers.release()
    }
  }

  function turnWheel(event: WheelEvent) {
    event.preventDefault()
    const pixels = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 33 : 1
    handlers.zoom(locate(event), Math.exp(-event.deltaY * pixels * wheelStrength))
  }

  canvas.addEventListener('pointerdown', start)
  canvas.addEventListener('pointermove', move)
  canvas.addEventListener('pointerup', end)
  canvas.addEventListener('pointercancel', end)
  canvas.addEventListener('pointerleave', () => handlers.hover(null))
  canvas.addEventListener('wheel', turnWheel, { passive: false })

  function cancel() {
    pointers.clear()
    stopDragging()
  }

  return { cancel }
}
