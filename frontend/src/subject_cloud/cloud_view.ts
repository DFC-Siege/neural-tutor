import { readCloudColors, type CloudColors } from './drawing/cloud_colors'
import type { Scene } from './drawing/scene'
import { createScenePainter } from './drawing/scene_painter'
import { advanceTransitions, createTransitions } from './drawing/transitions'
import { createCamera } from './interaction/camera'
import { moveSubjects, returnHome } from './interaction/cloud_motion'
import { describeHighlight, type CloudSelection } from './interaction/highlight'
import { controlWithPointer } from './interaction/pointer_control'
import { layOutCloud } from './layout/cloud_layout'
import { loadHomes, saveHomes } from './layout/saved_homes'
import {
  measureDistance,
  type CloudSubject,
  type CloudTopic,
  type Point,
  type SubjectMap,
} from './map/subject_map'
import { describeForces } from './settings/cloud_forces'
import type { CloudSettings } from './settings/cloud_settings'

export type CloudHandlers = {
  select: (selection: CloudSelection) => void
  openSubject: (subject: CloudSubject) => void
}

export type CloudView = ReturnType<typeof createCloudView>

const nothing: CloudSelection = { kind: 'nothing' }
const largestPressDistance = 20
const openingScale = 0.95
const largestFrameGap = 24

export function createCloudView(
  canvas: HTMLCanvasElement,
  firstMap: SubjectMap,
  firstSettings: CloudSettings,
  handlers: CloudHandlers,
) {
  const camera = createCamera()
  const painter = createScenePainter(canvas)
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)')
  let map = firstMap
  let settings = firstSettings
  let forces = describeForces(settings)
  let colors: CloudColors = readCloudColors(map)
  let transitions = createTransitions()
  let selected = nothing
  let hovered = nothing
  let searchText = ''
  let highlight = describeHighlight(map, nothing, searchText)
  let favoriteSubjectIds: ReadonlySet<string> = new Set()
  let heldSubject: CloudSubject | null = null
  const screenShape = canvas.clientWidth < canvas.clientHeight ? 'portrait' : 'landscape'
  let layoutState: 'current' | 'outdated' = 'current'
  let motionState: 'moving' | 'resting' = 'resting'
  let requestedFrame: number | null = null
  let lastFrameAt = 0

  layOutCloud(map, forces, screenShape, loadHomes(map, settings))
  saveHomes(map, settings)

  function requestFrame() {
    requestedFrame ??= requestAnimationFrame(showFrame)
  }

  function showFrame(now: number) {
    requestedFrame = null
    if (layoutState === 'outdated') {
      rearrange()
    }
    const elapsed = Math.min(largestFrameGap, now - lastFrameAt)
    lastFrameAt = now
    const isTravelling = camera.advance(now)
    if (motionState === 'moving') {
      advanceMotion(elapsed)
    }
    const scene: Scene = {
      map,
      camera,
      forces,
      colors,
      highlight,
      transitions,
      favoriteSubjectIds,
      fontFamily: getComputedStyle(canvas).fontFamily,
    }
    const isChanging = advanceTransitions(scene)
    painter.paint(scene, selected.kind === 'subject' ? selected.subject : null)
    if (isTravelling || isChanging || motionState === 'moving') {
      requestFrame()
    }
  }

  function advanceMotion(elapsed: number) {
    if (settings.movement === 0 || reducedMotion.matches) {
      returnHome(map, heldSubject)
      motionState = heldSubject === null ? 'resting' : 'moving'
    } else {
      motionState = moveSubjects(map, heldSubject, forces.keptSpeed, elapsed)
    }
  }

  function startMotion() {
    motionState = 'moving'
    requestFrame()
  }

  function rearrange() {
    layoutState = 'current'
    const previousPositions = new Map(map.subjects.map(({ id, position }) => [id, position]))
    layOutCloud(map, forces, screenShape, new Map())
    saveHomes(map, settings)
    for (const subject of map.subjects) {
      subject.position = previousPositions.get(subject.id) ?? subject.position
    }
    fit(true)
    motionState = 'moving'
  }

  function fit(isAnimated: boolean) {
    camera.fit(map.subjects, map.isSmall ? 1.7 : 1.3, isAnimated && !reducedMotion.matches)
  }

  function updateHighlight() {
    highlight = describeHighlight(map, chooseVisibleSelection(), searchText)
    requestFrame()
  }

  function chooseVisibleSelection(): CloudSelection {
    const isSubjectHovered = hovered.kind === 'subject'
    const hasNarrowSelection =
      selected.kind === 'subject' || (selected.kind === 'topic' && selected.topic.parent !== null)
    return isSubjectHovered || (hovered.kind !== 'nothing' && !hasNarrowSelection)
      ? hovered
      : selected
  }

  function findSelectionAt(point: Point): CloudSelection {
    const subject = findSubject(point)
    if (subject !== null) {
      return { kind: 'subject', subject }
    }
    const topic = painter.findGroupAt(point)
    return topic === null ? nothing : { kind: 'topic', topic }
  }

  function findSubject(point: Point): CloudSubject | null {
    let nearest: CloudSubject | null = null
    let nearestDistance = largestPressDistance
    for (const subject of map.subjects) {
      const distance = measureDistance(camera.toScreen(subject.position), point)
      if (distance < nearestDistance) {
        nearest = subject
        nearestDistance = distance
      }
    }
    return nearest
  }

  function hover(selection: CloudSelection) {
    if (!isSameSelection(selection, hovered)) {
      hovered = selection
      updateHighlight()
    }
  }

  function select(selection: CloudSelection) {
    selected = isSameSelection(selection, selected) ? nothing : selection
    if (selected.kind === 'subject') {
      showOnScreen(selected.subject)
    }
    handlers.select(selected)
    updateHighlight()
  }

  function showOnScreen(subject: CloudSubject) {
    const { x, y } = camera.toScreen(subject.home)
    const { width, height } = camera.size
    const cardWidth = width > 700 ? 340 : 0
    const cardHeight = width > 700 ? 0 : height * 0.45
    if (x < 60 || y < 60 || x > width - 60 - cardWidth || y > height - 60 - cardHeight) {
      camera.centerOn(subject.home, { x: cardWidth / 2, y: cardHeight / 2 })
    }
  }

  controlWithPointer(canvas, {
    findSubject,
    hover(point) {
      const selection = point === null ? nothing : findSelectionAt(point)
      canvas.style.cursor = selection.kind === 'subject' ? 'pointer' : 'grab'
      hover(selection)
    },
    press: (point) => select(findSelectionAt(point)),
    open(point) {
      const subject = findSubject(point)
      if (subject !== null) {
        handlers.openSubject(subject)
      }
    },
    drag(subject, point) {
      heldSubject = subject
      subject.position = camera.toWorld(point)
      canvas.style.cursor = 'grabbing'
      hover({ kind: 'subject', subject })
      startMotion()
    },
    release() {
      if (heldSubject !== null) {
        heldSubject = null
        canvas.style.cursor = 'grab'
        hover(nothing)
        startMotion()
      }
    },
    pan(x, y) {
      camera.moveBy(x, y)
      requestFrame()
    },
    zoom(point, factor) {
      camera.zoomAt(point, factor, false)
      requestFrame()
    },
  })

  return {
    select,
    clearSelection() {
      hovered = nothing
      select(nothing)
    },
    hoverSubject(subjectId: string | null) {
      const subject = map.subjects.find(({ id }) => id === subjectId)
      hover(subject === undefined ? nothing : { kind: 'subject', subject })
    },
    showMap(changedMap: SubjectMap) {
      map = changedMap
      transitions = createTransitions()
      colors = readCloudColors(map)
      heldSubject = null
      layOutCloud(map, forces, screenShape, loadHomes(map, settings))
      saveHomes(map, settings)
      fit(true)
      this.clearSelection()
    },
    showFavorites(subjectIds: ReadonlySet<string>) {
      favoriteSubjectIds = subjectIds
      requestFrame()
    },
    search(text: string) {
      searchText = text.trim().toLowerCase()
      updateHighlight()
    },
    changeSettings(changedSettings: CloudSettings) {
      settings = changedSettings
      forces = describeForces(settings)
      layoutState = 'outdated'
      requestFrame()
    },
    describeTopicColor: (topic: CloudTopic) => colors.topics.get(topic)?.hex ?? colors.content,
    refreshColors() {
      colors = readCloudColors(map)
      requestFrame()
    },
    zoomBy(factor: number) {
      const middle = { x: camera.size.width / 2, y: camera.size.height / 2 }
      camera.zoomAt(middle, factor, !reducedMotion.matches)
      requestFrame()
    },
    showAll() {
      this.clearSelection()
      fit(true)
    },
    resize(width: number, height: number) {
      const isFirstSize = camera.size.width === 0
      painter.resize(width, height)
      Object.assign(camera.size, { width, height })
      fit(false)
      if (isFirstSize) {
        for (const { position } of map.subjects) {
          position.x *= openingScale
          position.y *= openingScale
        }
        startMotion()
      }
      requestFrame()
    },
    release() {
      if (requestedFrame !== null) {
        cancelAnimationFrame(requestedFrame)
      }
      painter.release()
    },
  }
}

function isSameSelection(first: CloudSelection, second: CloudSelection): boolean {
  switch (first.kind) {
    case 'nothing':
      return second.kind === 'nothing'
    case 'subject':
      return second.kind === 'subject' && first.subject === second.subject
    case 'topic':
      return second.kind === 'topic' && first.topic === second.topic
  }
}
