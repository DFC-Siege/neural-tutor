import type { CloudSubject, Point } from '../map/subject_map'
import {
  createNameBox,
  isFree,
  isInside,
  keepInside,
  type Box,
  type PlacedName,
} from './name_placement'
import { measureRadius, rateProminence, type Scene } from './scene'
import { findTopicNames } from './topic_names'
import { findShine } from './transitions'

const smallestReadableProminence = 0.05
const textHeight = 13

export function drawNames(context: CanvasRenderingContext2D, scene: Scene) {
  const takenBoxes = scene.map.subjects.map((subject): Box => {
    const { x, y } = scene.camera.toScreen(subject.position)
    const radius = measureRadius(subject, scene.camera)
    return { left: x - radius, top: y - radius, right: x + radius, bottom: y + radius }
  })
  const { subject: focusedSubject } = scene.highlight
  const otherSubjects = scene.map.subjects.filter((subject) => subject !== focusedSubject)
  const names = [
    ...findSubjectNames(context, scene, focusedSubject ? [focusedSubject] : [], takenBoxes),
    ...findTopicNames(context, scene, takenBoxes),
    ...findSubjectNames(context, scene, otherSubjects, takenBoxes),
  ]
  context.textAlign = 'center'
  context.lineJoin = 'round'
  for (const { text, font, position, opacity, underline } of names) {
    context.globalAlpha = opacity
    context.font = font
    context.lineWidth = 3.5
    context.strokeStyle = `${scene.colors.background}cc`
    context.strokeText(text, position.x, position.y)
    context.fillStyle = scene.colors.content
    context.fillText(text, position.x, position.y)
    if (underline !== null) {
      context.fillStyle = underline
      context.fillRect(position.x - 14, position.y + 6, 28, 3)
    }
  }
  context.globalAlpha = 1
}

function findSubjectNames(
  context: CanvasRenderingContext2D,
  scene: Scene,
  subjects: CloudSubject[],
  takenBoxes: Box[],
): PlacedName[] {
  const { camera, highlight, favoriteSubjectIds, fontFamily } = scene
  const names: PlacedName[] = []
  const inOrderOfImportance = subjects
    .map((subject) => ({ subject, importance: rateImportance(scene, subject) }))
    .sort((first, second) => second.importance - first.importance)
  for (const { subject } of inOrderOfImportance) {
    const { x, y } = camera.toScreen(subject.position)
    const isEmphasized = highlight.emphasis?.has(subject) ?? false
    const prominence = isEmphasized ? 1 : rateProminence(scene, subject)
    const isVisible = x > 0 && y > 0 && x < camera.size.width && y < camera.size.height
    if (!isVisible || prominence < smallestReadableProminence) {
      continue
    }
    const isFocused = subject === highlight.subject
    const { title } = subject.overview
    const text = favoriteSubjectIds.has(subject.id) ? `★ ${title}` : title
    const font = `${isFocused || subject.breadth === 1 ? 600 : 400} ${textHeight}px ${fontFamily}`
    context.font = font
    const halfWidth = context.measureText(text).width / 2 + 3
    const radius = measureRadius(subject, camera)
    const candidates = listNamePositions({ x, y }, radius, halfWidth).filter((position) =>
      isInside(createNameBox(position, halfWidth, textHeight), camera.size),
    )
    const fallback = keepInside({ x, y: y + radius + 15 }, halfWidth, textHeight, camera.size)
    const position =
      candidates.find((candidate) =>
        isFree(createNameBox(candidate, halfWidth, textHeight), takenBoxes),
      ) ?? (isFocused ? fallback : undefined)
    if (position !== undefined) {
      takenBoxes.push(createNameBox(position, halfWidth, textHeight))
      const opacity = findShine(scene, subject).opacity * prominence
      names.push({ text, font, position, opacity, underline: null })
    }
  }
  return names
}

function rateImportance({ highlight, favoriteSubjectIds }: Scene, subject: CloudSubject): number {
  return (
    (4 - subject.breadth) * 12 +
    (highlight.emphasis?.get(subject) ?? 0) * 90 +
    (favoriteSubjectIds.has(subject.id) ? 9 : 0) +
    subject.neighbors.size +
    subject.topics.length
  )
}

function listNamePositions({ x, y }: Point, radius: number, halfWidth: number): Point[] {
  const below = y + radius + 15
  const above = y - radius - 7
  const beside = radius + 6 + halfWidth
  const aside = halfWidth * 0.7
  return [
    { x, y: below },
    { x: x + beside, y: y + 4 },
    { x: x - beside, y: y + 4 },
    { x, y: above },
    { x: x + aside, y: below },
    { x: x - aside, y: below },
    { x: x + aside, y: above },
    { x: x - aside, y: above },
  ]
}
