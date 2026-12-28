import type { CloudSubject, CloudTopic, Point } from '../map/subject_map'
import { createCloudDrawing } from './cloud_drawing'
import { drawConnections } from './connection_drawing'
import { findOwner, type DensityGrid } from './density_grid'
import { drawNames } from './name_drawing'
import type { Scene } from './scene'
import { createGlowDrawing, drawSubjects } from './subject_drawing'

const largestPixelRatio = 2

export function createScenePainter(canvas: HTMLCanvasElement, repaint: () => void) {
  const context = canvas.getContext('2d')
  const cloudDrawing = createCloudDrawing(repaint)
  const drawGlow = createGlowDrawing()
  let grid: DensityGrid | null = null
  let pixelRatio = 1

  function resize(width: number, height: number) {
    pixelRatio = Math.min(largestPixelRatio, window.devicePixelRatio || 1)
    canvas.width = Math.round(width * pixelRatio)
    canvas.height = Math.round(height * pixelRatio)
  }

  function paint(scene: Scene, selectedSubject: CloudSubject | null) {
    const { width, height } = scene.camera.size
    if (context === null || width === 0 || height === 0) {
      return
    }
    context.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0)
    context.clearRect(0, 0, width, height)
    grid = cloudDrawing.draw(context, scene, pixelRatio)
    drawGlow(context, scene)
    drawConnections(context, scene)
    drawSubjects(context, scene, selectedSubject)
    drawNames(context, scene)
  }

  function findGroupAt(point: Point): CloudTopic | null {
    return grid === null ? null : findOwner(grid, point)
  }

  return { resize, paint, findGroupAt, release: cloudDrawing.release }
}
