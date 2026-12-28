import { findGroup } from '../map/subject_map'
import { findCurveMiddle, findTopicColor, type Scene } from './scene'

export function drawConnections(context: CanvasRenderingContext2D, scene: Scene) {
  const { map, camera, colors, highlight, transitions } = scene
  const inDrawingOrder = [...map.connections].sort(
    (first, second) => Number(first.crossesGroups) - Number(second.crossesGroups),
  )
  for (const connection of inDrawingOrder) {
    const { from, to, crossesGroups, kind } = connection
    const start = camera.toScreen(from.position)
    const end = camera.toScreen(to.position)
    const isFocused =
      highlight.subject !== null && (from === highlight.subject || to === highlight.subject)
    context.globalAlpha = transitions.connections.get(connection) ?? 0
    context.lineWidth = isFocused ? 2.25 : crossesGroups ? 2 : 1.25
    context.setLineDash(kind === 'related_to' ? [crossesGroups ? 7 : 5, 5] : [])
    context.beginPath()
    context.moveTo(start.x, start.y)
    if (crossesGroups) {
      const middle = camera.toScreen(findCurveMiddle(connection))
      const gradient = context.createLinearGradient(start.x, start.y, end.x, end.y)
      gradient.addColorStop(0.15, findTopicColor(scene, findGroup(from)).line)
      gradient.addColorStop(0.85, findTopicColor(scene, findGroup(to)).line)
      context.strokeStyle = gradient
      context.quadraticCurveTo(middle.x, middle.y, end.x, end.y)
    } else {
      context.strokeStyle = colors.content
      context.lineTo(end.x, end.y)
    }
    context.stroke()
  }
  context.setLineDash([])
  context.globalAlpha = 1
}
