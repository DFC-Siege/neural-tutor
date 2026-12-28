import { linkIntoOneShape } from '../layout/spanning_links'
import {
  findGroup,
  type CloudConnection,
  type CloudSubject,
  type Point,
  type SubjectPair,
} from '../map/subject_map'
import type { Highlight } from '../interaction/highlight'
import { createCloudShader } from './cloud_shader'
import { spreadDrops, type DensityGrid, type Drop } from './density_grid'
import { mixColors, type Oklab } from './oklab'
import { renderPlainCloud } from './plain_cloud'
import {
  findCurveMiddle,
  findTopicColor,
  rateSubtopicDetail,
  smoothStep,
  type Scene,
} from './scene'
import { findShine } from './transitions'

type Bridge = { pair: SubjectPair; middle: (() => Point) | null }

const cloudOpacity = 0.55
const cloudOpacityLostToHighlight = 0.74
const highlightOpacity = 0.62
const highlightSize = 0.86
const longestArm = 440
const smallestDeviation = 10

export function createCloudDrawing(repaint: () => void) {
  const shader = createCloudShader(repaint)
  let litHighlight: Highlight | null = null
  let litBridges: Bridge[] = []

  function paint(
    context: CanvasRenderingContext2D,
    scene: Scene,
    grid: DensityGrid,
    opacity: number,
    pixelRatio: number,
  ) {
    const { camera } = scene
    const image = shader?.render(grid, camera, pixelRatio) ?? renderPlainCloud(grid)
    const width = shader === null ? grid.columns * grid.cellSize : camera.size.width
    const height = shader === null ? grid.rows * grid.cellSize : camera.size.height
    context.globalAlpha = opacity
    context.drawImage(image, 0, 0, width, height)
    context.globalAlpha = 1
  }

  function draw(context: CanvasRenderingContext2D, scene: Scene, pixelRatio: number): DensityGrid {
    const { map, camera, forces, highlight, transitions } = scene
    const width = (map.isSmall ? 42 : 35) * camera.zoom * forces.spacing ** 0.6
    const deviation = Math.max(smallestDeviation, width)
    const cellSize = Math.max(4, deviation * 0.38)
    const { highlightShare } = transitions
    const drops = createCloudDrops(scene)
    const grid = spreadDrops(drops, camera, deviation, cellSize)
    const opacity = cloudOpacity * (1 - cloudOpacityLostToHighlight * highlightShare)
    paint(context, scene, grid, opacity, pixelRatio)

    if (highlight.leadingGroup !== null && highlight !== litHighlight) {
      litHighlight = highlight
      litBridges = bridgeInvolvedSubjects(scene)
    }
    if (highlightShare > 0) {
      const litDrops = createLitDrops(scene, litBridges)
      const litGrid = spreadDrops(litDrops, camera, deviation * highlightSize, cellSize)
      paint(context, scene, litGrid, highlightOpacity * highlightShare, pixelRatio)
    }
    return grid
  }

  return { draw, release: () => shader?.release() }
}

function createCloudDrops(scene: Scene): Drop[] {
  const { map, forces } = scene
  const armLength = longestArm * Math.sqrt(forces.spacing) * Math.max(1, forces.groupPush)
  const drops = map.subjects.map((subject) => createSubjectDrop(scene, subject, 1))
  for (const pair of map.groups.flatMap(({ links }) => links)) {
    drops.push(...createBridgeDrops(scene, { pair, middle: null }, 0.42, 0))
  }
  for (const connection of map.connections.filter(({ crossesGroups }) => crossesGroups)) {
    const { from, to } = connection
    const length = Math.hypot(from.position.x - to.position.x, from.position.y - to.position.y)
    if (length < armLength) {
      drops.push(...createBridgeDrops(scene, bendAlong(connection), 0.34, 0.5))
    }
  }
  return drops
}

function createLitDrops(scene: Scene, bridges: Bridge[]): Drop[] {
  const subjectDrops = scene.map.subjects
    .map((subject) => createSubjectDrop(scene, subject, findShine(scene, subject).involvement))
    .filter(({ weight }) => weight > 0)
  const bridgeDrops = bridges.flatMap((bridge) => {
    const [first, second] = bridge.pair.map((subject) => findShine(scene, subject).involvement)
    return createBridgeDrops(scene, bridge, 0.5 * Math.min(first ?? 0, second ?? 0), 0)
  })
  return [...subjectDrops, ...bridgeDrops.filter(({ weight }) => weight > 0)]
}

function bridgeInvolvedSubjects({ map, highlight }: Scene): Bridge[] {
  const { involvedSubjects, leadingGroup, subject } = highlight
  const shape = linkIntoOneShape([...involvedSubjects], [])
  const crossings = map.connections.filter(
    ({ from, to, crossesGroups }) =>
      crossesGroups &&
      involvedSubjects.has(from) &&
      involvedSubjects.has(to) &&
      (subject === null
        ? findGroup(from) === leadingGroup || findGroup(to) === leadingGroup
        : from === subject || to === subject),
  )
  return [...shape.map((pair) => ({ pair, middle: null })), ...crossings.map(bendAlong)]
}

function bendAlong(connection: CloudConnection): Bridge {
  return { pair: [connection.from, connection.to], middle: () => findCurveMiddle(connection) }
}

function findTone(scene: Scene, subject: CloudSubject): Oklab {
  const groupColor = findTopicColor(scene, findGroup(subject)).oklab
  const topicColor = findTopicColor(scene, subject.mainTopic).oklab
  return mixColors(groupColor, topicColor, 0.8 + 0.2 * rateSubtopicDetail(scene))
}

function createSubjectDrop(scene: Scene, subject: CloudSubject, weight: number): Drop {
  return {
    point: subject.position,
    color: findTone(scene, subject),
    group: findGroup(subject),
    weight,
    colorWeight: 1,
    size: 1,
  }
}

function createBridgeDrops(
  scene: Scene,
  { pair: [first, second], middle }: Bridge,
  weight: number,
  narrowing: number,
): Drop[] {
  const start = first.position
  const end = second.position
  const length = Math.hypot(start.x - end.x, start.y - end.y)
  const parts = Math.max(2, Math.ceil(length / (narrowing > 0 ? 17 : 30)))
  const firstTone = findTone(scene, first)
  const secondTone = findTone(scene, second)
  const bend = middle?.() ?? { x: (start.x + end.x) / 2, y: (start.y + end.y) / 2 }
  return Array.from({ length: parts - 1 }, (_, index) => {
    const share = (index + 1) / parts
    const rest = 1 - share
    return {
      point: {
        x: rest * rest * start.x + 2 * share * rest * bend.x + share * share * end.x,
        y: rest * rest * start.y + 2 * share * rest * bend.y + share * share * end.y,
      },
      color: mixColors(firstTone, secondTone, smoothStep(0.2, 0.8, share)),
      group: findGroup(share < 0.5 ? first : second),
      weight,
      colorWeight: 0.3,
      size: 1 - narrowing * Math.sin(Math.PI * share),
    }
  })
}
