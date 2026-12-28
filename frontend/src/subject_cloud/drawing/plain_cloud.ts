import type { DensityGrid } from './density_grid'
import { convertToRgb } from './oklab'
import { smoothStep } from './scene'

export function renderPlainCloud({ columns, rows, cells }: DensityGrid): HTMLCanvasElement {
  const canvas = document.createElement('canvas')
  canvas.width = columns
  canvas.height = rows
  const image = new ImageData(columns, rows)
  for (let index = 0; index < columns * rows * 4; index += 4) {
    const density = cells[index]!
    if (density < 0.03) {
      continue
    }
    const [red, green, blue] = convertToRgb([
      cells[index + 1]! / density,
      cells[index + 2]! / density,
      cells[index + 3]! / density,
    ])
    image.data.set([red, green, blue, 255 * smoothStep(0.1, 0.72, density)], index)
  }
  canvas.getContext('2d')?.putImageData(image, 0, 0)
  return canvas
}
