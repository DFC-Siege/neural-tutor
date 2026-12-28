import { findStage } from '../map/knowledge'
import { findGroup, type CloudSubject } from '../map/subject_map'
import { mixColors, parseHexColor, type Rgb } from './oklab'
import {
  findTopicColor,
  measureRadius,
  rateProminence,
  rateSubtopicDetail,
  type Scene,
} from './scene'
import { findShine } from './transitions'

const fullTurn = 2 * Math.PI
const glowImageSize = 192
const warmWhite: Rgb = [255, 250, 244]
const glowSteps = {
  dark: [
    [0, 0.8, 0.95],
    [0.14, 0.62, 0.62],
    [0.32, 0.42, 0.27],
    [0.6, 0.3, 0.08],
    [1, 0.3, 0],
  ],
  light: [
    [0, 0, 0.9],
    [0.2, 0, 0.6],
    [0.42, 0, 0.28],
    [0.7, 0, 0.08],
    [1, 0, 0],
  ],
} as const

export function createGlowDrawing() {
  const images = new Map<string, HTMLCanvasElement>()

  function findImage(color: string, brightness: 'light' | 'dark'): HTMLCanvasElement {
    const key = brightness + color
    const image = images.get(key) ?? createGlowImage(color, brightness)
    images.set(key, image)
    return image
  }

  return (context: CanvasRenderingContext2D, scene: Scene) => {
    const { map, camera, colors } = scene
    context.globalCompositeOperation = colors.brightness === 'dark' ? 'screen' : 'source-over'
    for (const subject of map.subjects) {
      const { energy } = findShine(scene, subject)
      const { x, y } = camera.toScreen(subject.position)
      const magnification = Math.min(1.5, Math.max(1, camera.nearness ** 0.4))
      const radius = measureRadius(subject, camera) * (3.4 + 3.2 * energy) * magnification
      const color = findTopicColor(scene, findGroup(subject)).hex
      context.globalAlpha = energy
      context.drawImage(
        findImage(color, colors.brightness),
        x - radius,
        y - radius,
        radius * 2,
        radius * 2,
      )
    }
    context.globalCompositeOperation = 'source-over'
    context.globalAlpha = 1
  }
}

function createGlowImage(color: string, brightness: 'light' | 'dark'): HTMLCanvasElement {
  const image = document.createElement('canvas')
  image.width = image.height = glowImageSize
  const context = image.getContext('2d')
  const middle = glowImageSize / 2
  const gradient = context?.createRadialGradient(middle, middle, 0, middle, middle, middle)
  if (!context || !gradient) {
    return image
  }
  for (const [position, whiteness, opacity] of glowSteps[brightness]) {
    const [red, green, blue] = mixColors(parseHexColor(color), warmWhite, whiteness)
    gradient.addColorStop(position, `rgba(${red}, ${green}, ${blue}, ${opacity})`)
  }
  context.fillStyle = gradient
  context.fillRect(0, 0, glowImageSize, glowImageSize)
  return image
}

export function drawSubjects(
  context: CanvasRenderingContext2D,
  scene: Scene,
  selectedSubject: CloudSubject | null,
) {
  const { map, camera, colors, highlight } = scene
  for (const subject of map.subjects) {
    const { x, y } = camera.toScreen(subject.position)
    const radius = measureRadius(subject, camera)
    const prominence = highlight.emphasis?.has(subject)
      ? 1
      : 0.5 + 0.5 * rateProminence(scene, subject)
    context.globalAlpha = findShine(scene, subject).opacity * prominence

    fillCircle(context, x, y, radius + 2, colors.background)
    context.lineWidth = 2
    strokeArc(context, x, y, radius - 1, 0, fullTurn, colors.content)
    const stage = findStage(subject.overview.progress)
    if (stage === 'learned') {
      fillCircle(context, x, y, radius - 1, colors.content)
    } else if (stage === 'started') {
      context.beginPath()
      context.arc(x, y, radius - 1, Math.PI / 2, (3 * Math.PI) / 2)
      context.fillStyle = colors.content
      context.fill()
    }

    drawTopicRing(context, scene, subject, x, y, radius + 3.5)
    if (subject === selectedSubject) {
      context.lineWidth = 2.5
      strokeArc(context, x, y, radius + 8, 0, fullTurn, colors.accent)
    }
  }
  context.globalAlpha = 1
}

function drawTopicRing(
  context: CanvasRenderingContext2D,
  scene: Scene,
  subject: CloudSubject,
  x: number,
  y: number,
  radius: number,
) {
  const showsSubtopics = rateSubtopicDetail(scene) > 0.5
  const ringColors = new Set(
    subject.topics.map(
      (topic) => findTopicColor(scene, showsSubtopics ? topic : (topic.parent ?? topic)).hex,
    ),
  )
  if (ringColors.size < 2) {
    return
  }
  const partLength = fullTurn / ringColors.size
  const gap = 0.12
  context.lineWidth = 2.5
  Array.from(ringColors).forEach((color, index) => {
    const start = index * partLength - Math.PI / 2
    strokeArc(context, x, y, radius, start + gap, start + partLength - gap, color)
  })
}

function fillCircle(
  context: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
  color: string,
) {
  context.beginPath()
  context.arc(x, y, Math.max(0.5, radius), 0, fullTurn)
  context.fillStyle = color
  context.fill()
}

function strokeArc(
  context: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
  start: number,
  end: number,
  color: string,
) {
  context.beginPath()
  context.arc(x, y, Math.max(0.5, radius), start, end)
  context.strokeStyle = color
  context.stroke()
}
