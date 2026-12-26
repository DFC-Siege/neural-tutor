export type PlotArea = { left: number; right: number; bottom: number; top: number }

const sampleCount = 400

export function describeCurve(
  calculate: (x: number) => number,
  { left, right, bottom, top }: PlotArea,
  width: number,
  height: number,
): string {
  const margin = (top - bottom) * 2
  let isDrawing = false
  let path = ''
  for (let sample = 0; sample <= sampleCount; sample += 1) {
    const x = left + ((right - left) * sample) / sampleCount
    const y = calculate(x)
    if (!Number.isFinite(y) || y > top + margin || y < bottom - margin) {
      isDrawing = false
      continue
    }
    const horizontal = ((x - left) / (right - left)) * width
    const vertical = ((top - y) / (top - bottom)) * height
    path += `${isDrawing ? 'L' : 'M'}${horizontal.toFixed(1)} ${vertical.toFixed(1)}`
    isDrawing = true
  }
  return path
}

export function listGridLines(start: number, end: number): number[] {
  const roughDistance = (end - start) / 8
  const magnitude = 10 ** Math.floor(Math.log10(roughDistance))
  const distance = ([1, 2, 5].find((factor) => factor * magnitude >= roughDistance) ?? 10) * magnitude
  const firstLine = Math.ceil(start / distance)
  const lastLine = Math.floor(end / distance)
  return Array.from({ length: lastLine - firstLine + 1 }, (_, index) =>
    Number(((firstLine + index) * distance).toPrecision(12)),
  )
}

export function fitPlotArea(
  calculations: ((x: number) => number)[],
  left: number,
  right: number,
): PlotArea {
  const samples = Array.from({ length: 101 }, (_, i) => left + ((right - left) * i) / 100)
  const values = calculations
    .flatMap((calculate) => samples.map(calculate))
    .filter(Number.isFinite)
    .sort((first, second) => first - second)
  const lowest = values[Math.floor(values.length * 0.05)] ?? 0
  const highest = values[Math.floor(values.length * 0.95)] ?? 0
  const largestDistance = Math.max(Math.abs(lowest), Math.abs(highest))
  if (largestDistance <= 10 && largestDistance >= 2) {
    return { left, right, bottom: -10, top: 10 }
  }
  const margin = (highest - lowest || Math.abs(highest) || 1) * 0.15
  return { left, right, bottom: Math.min(lowest, 0) - margin, top: Math.max(highest, 0) + margin }
}

export function zoomPlotArea({ left, right, bottom, top }: PlotArea, factor: number): PlotArea {
  const [centerX, centerY] = [(left + right) / 2, (bottom + top) / 2]
  const [halfWidth, halfHeight] = [((right - left) / 2) * factor, ((top - bottom) / 2) * factor]
  return {
    left: centerX - halfWidth,
    right: centerX + halfWidth,
    bottom: centerY - halfHeight,
    top: centerY + halfHeight,
  }
}

export function movePlotArea(area: PlotArea, distanceX: number, distanceY: number): PlotArea {
  return {
    left: area.left + distanceX,
    right: area.right + distanceX,
    bottom: area.bottom + distanceY,
    top: area.top + distanceY,
  }
}
