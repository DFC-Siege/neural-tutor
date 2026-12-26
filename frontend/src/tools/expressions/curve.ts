export type Curve = {
  text: string
  strokeClass: string
  backgroundClass: string
  calculate: (x: number) => number
}

export const curveClasses = [
  { strokeClass: 'stroke-first-curve', backgroundClass: 'bg-first-curve' },
  { strokeClass: 'stroke-second-curve', backgroundClass: 'bg-second-curve' },
  { strokeClass: 'stroke-third-curve', backgroundClass: 'bg-third-curve' },
]
