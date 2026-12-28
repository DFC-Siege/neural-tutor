import type { Camera } from '../interaction/camera'
import type { CloudTopic, Point } from '../map/subject_map'
import type { Oklab } from './oklab'

export type Drop = {
  point: Point
  color: Oklab
  group: CloudTopic
  weight: number
  colorWeight: number
  size: number
}

export type DensityGrid = {
  columns: number
  rows: number
  cellSize: number
  cells: Float32Array
  owners: (CloudTopic | undefined)[]
}

const reachInDeviations = 2.5
const smallestOwnedDensity = 0.35
const strongestColorRestoration = 2.6

export function spreadDrops(
  drops: Drop[],
  camera: Camera,
  deviation: number,
  cellSize: number,
): DensityGrid {
  const columns = Math.ceil(camera.size.width / cellSize)
  const rows = Math.ceil(camera.size.height / cellSize)
  const cells = new Float32Array(columns * rows * 4)
  const colorWeights = new Float32Array(columns * rows)
  const chromas = new Float32Array(columns * rows)
  const strongest = new Float32Array(columns * rows)
  const owners: (CloudTopic | undefined)[] = new Array(columns * rows)

  for (const { point, color, group, weight, colorWeight, size } of drops) {
    const position = camera.toScreen(point)
    const centerColumn = position.x / cellSize
    const centerRow = position.y / cellSize
    const spread = (deviation * size) / cellSize
    const reach = Math.ceil(spread * reachInDeviations)
    const firstColumn = Math.max(0, Math.floor(centerColumn - reach))
    const lastColumn = Math.min(columns - 1, Math.ceil(centerColumn + reach))
    const firstRow = Math.max(0, Math.floor(centerRow - reach))
    const lastRow = Math.min(rows - 1, Math.ceil(centerRow + reach))
    const [lightness, greenRed, blueYellow] = color
    const chroma = Math.hypot(greenRed, blueYellow)
    const divisor = 2 * spread * spread
    const across: number[] = []
    for (let column = firstColumn; column <= lastColumn; column++) {
      across.push(Math.exp(-((column + 0.5 - centerColumn) ** 2) / divisor))
    }
    for (let row = firstRow; row <= lastRow; row++) {
      const down = weight * Math.exp(-((row + 0.5 - centerRow) ** 2) / divisor)
      for (let column = firstColumn; column <= lastColumn; column++) {
        const density = down * across[column - firstColumn]!
        const share = colorWeight * density * Math.sqrt(density) + 1e-9
        const index = row * columns + column
        cells[index * 4]! += density
        cells[index * 4 + 1]! += share * lightness
        cells[index * 4 + 2]! += share * greenRed
        cells[index * 4 + 3]! += share * blueYellow
        colorWeights[index]! += share
        chromas[index]! += share * chroma
        if (density > strongest[index]!) {
          strongest[index] = density
          owners[index] = group
        }
      }
    }
  }

  for (let index = 0; index < columns * rows; index++) {
    const density = cells[index * 4]!
    if (density < smallestOwnedDensity) {
      owners[index] = undefined
    }
    if (density > 0) {
      const weight = colorWeights[index]!
      const greenRed = cells[index * 4 + 2]! / weight
      const blueYellow = cells[index * 4 + 3]! / weight
      const fullChroma = (0.9 * chromas[index]!) / weight
      const chroma = Math.max(0.004, Math.hypot(greenRed, blueYellow))
      const restoration = Math.max(1, Math.min(strongestColorRestoration, fullChroma / chroma))
      cells[index * 4 + 1] = (density * cells[index * 4 + 1]!) / weight
      cells[index * 4 + 2] = density * greenRed * restoration
      cells[index * 4 + 3] = density * blueYellow * restoration
    }
  }
  return { columns, rows, cellSize, cells, owners }
}

export function findOwner(grid: DensityGrid, { x, y }: Point): CloudTopic | null {
  const column = Math.floor(x / grid.cellSize)
  const row = Math.floor(y / grid.cellSize)
  return grid.owners[row * grid.columns + column] ?? null
}
