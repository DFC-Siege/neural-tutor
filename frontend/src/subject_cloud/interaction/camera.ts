import type { CloudSubject, Point } from '../map/subject_map'

type View = { x: number; y: number; zoom: number }

const animationInMilliseconds = 180
const smallestZoom = 0.2
const largestZoom = 4

export type Camera = ReturnType<typeof createCamera>

export function createCamera() {
  let view: View = { x: 0, y: 0, zoom: 1 }
  let journey: { from: View; to: View; startedAt: number } | null = null
  let fittingZoom = 1
  let framing: 'fitted' | 'moved' = 'fitted'
  const size = { width: 0, height: 0 }

  function goTo(destination: View, isAnimated: boolean) {
    journey = isAnimated ? { from: view, to: destination, startedAt: performance.now() } : null
    view = isAnimated ? view : destination
  }

  function advance(now: number): boolean {
    if (journey === null) {
      return false
    }
    const { from, to, startedAt } = journey
    const progress = Math.max(0, Math.min(1, (now - startedAt) / animationInMilliseconds))
    const eased = 1 - (1 - progress) ** 3
    view = {
      x: from.x + (to.x - from.x) * eased,
      y: from.y + (to.y - from.y) * eased,
      zoom: from.zoom + (to.zoom - from.zoom) * eased,
    }
    journey = progress < 1 ? journey : null
    return journey !== null
  }

  function toScreen({ x, y }: Point): Point {
    return {
      x: (x - view.x) * view.zoom + size.width / 2,
      y: (y - view.y) * view.zoom + size.height / 2,
    }
  }

  function toWorld({ x, y }: Point): Point {
    return {
      x: (x - size.width / 2) / view.zoom + view.x,
      y: (y - size.height / 2) / view.zoom + view.y,
    }
  }

  function fit(subjects: CloudSubject[], largestFittingZoom: number, isAnimated: boolean) {
    const horizontal = subjects.map(({ home }) => home.x)
    const vertical = subjects.map(({ home }) => home.y)
    const left = Math.min(...horizontal)
    const right = Math.max(...horizontal)
    const top = Math.min(...vertical)
    const bottom = Math.max(...vertical)
    const sideMargin = Math.min(130, size.width * 0.15)
    const heightMargin = Math.min(85, size.height * 0.13)
    const zoom = Math.max(
      smallestZoom,
      Math.min(
        (size.width - 2 * sideMargin) / Math.max(1, right - left),
        (size.height - 2 * heightMargin) / Math.max(1, bottom - top),
        largestFittingZoom,
      ),
    )
    goTo({ x: (left + right) / 2, y: (top + bottom) / 2, zoom }, isAnimated)
    fittingZoom = zoom
    framing = 'fitted'
  }

  function zoomAt(point: Point, factor: number, isAnimated: boolean) {
    const zoom = Math.max(smallestZoom, Math.min(largestZoom, view.zoom * factor))
    const { x, y } = toWorld(point)
    const destination = {
      x: x - (point.x - size.width / 2) / zoom,
      y: y - (point.y - size.height / 2) / zoom,
      zoom,
    }
    goTo(destination, isAnimated)
    framing = 'moved'
  }

  function moveBy(x: number, y: number) {
    goTo({ ...view, x: view.x - x / view.zoom, y: view.y - y / view.zoom }, false)
    framing = 'moved'
  }

  function centerOn({ x, y }: Point, offset: Point, isAnimated: boolean) {
    const destination = { x: x + offset.x / view.zoom, y: y + offset.y / view.zoom }
    goTo({ ...view, ...destination }, isAnimated)
    framing = 'moved'
  }

  return {
    size,
    advance,
    toScreen,
    toWorld,
    fit,
    zoomAt,
    moveBy,
    centerOn,
    get framing() {
      return framing
    },
    get zoom() {
      return view.zoom
    },
    get nearness() {
      return view.zoom / fittingZoom
    },
  }
}
