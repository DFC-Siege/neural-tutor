import { parseExpression, type VariableValues } from './expression'

export type Formula = {
  variables: string[]
  formattedText: string
  calculateDifference: (values: VariableValues) => number
}

const startingPoints = [1, 10, 0.1, 1000, 0.001, 1e6, 1e-6, -1, -100]
const maximumSteps = 200
const relativePrecision = 1e-12

export function parseFormula(text: string): Formula {
  const [leftText, rightText, ...remainder] = text.split('=')
  if (leftText === undefined || rightText === undefined || remainder.length > 0) {
    throw new Error('Write one equation with =, such as v = d / t')
  }
  const [left, right] = [parseExpression(leftText), parseExpression(rightText)]
  return {
    variables: [...new Set([...left.variables, ...right.variables])],
    formattedText: `${left.formattedText} = ${right.formattedText}`,
    calculateDifference: (values) => left.evaluate(values) - right.evaluate(values),
  }
}

export function parseKnownValues(inputs: string[]): VariableValues {
  return Object.fromEntries(
    inputs
      .map((input) => input.split('=').map((part) => part.trim()))
      .map(([name, value]) => [name ?? '', Number.parseFloat(value ?? '')] as const)
      .filter(([name, value]) => name !== '' && Number.isFinite(value)),
  )
}

export function solveFormula(
  { calculateDifference }: Formula,
  unknownVariable: string,
  knownValues: VariableValues,
): number | undefined {
  const measure = (value: number) =>
    calculateDifference({ ...knownValues, [unknownVariable]: value })
  for (const startingPoint of startingPoints) {
    const solution = followSecant(measure, startingPoint)
    if (solution !== undefined) {
      return solution
    }
  }
  return undefined
}

function followSecant(measure: (value: number) => number, start: number): number | undefined {
  let [previous, current] = [start, start * 1.1]
  let [previousDifference, difference] = [measure(previous), measure(current)]
  for (let step = 0; step < maximumSteps; step += 1) {
    if (difference === 0) {
      return current
    }
    const next = current - (difference * (current - previous)) / (difference - previousDifference)
    if (!Number.isFinite(next)) {
      return undefined
    }
    if (Math.abs(next - current) <= Math.abs(next) * relativePrecision) {
      return isSolution(measure, next) ? next : undefined
    }
    ;[previous, previousDifference] = [current, difference]
    ;[current, difference] = [next, measure(next)]
  }
  return undefined
}

function isSolution(measure: (value: number) => number, value: number): boolean {
  const [below, above] = [measure(value * (1 - 1e-6)), measure(value * (1 + 1e-6))]
  return Math.abs(measure(value)) <= Math.max(Math.abs(below), Math.abs(above))
}
