import { translate } from '../../localization/translate'
import { attempt } from '../attempt'
import { parseExpression, type Expression, type VariableValues } from './expression'
import { findRoot } from './solver'

export type Formula = {
  variables: string[]
  formattedText: string
  calculateDifference: (values: VariableValues) => number
}

const valueWithUnit = /^([-+]?[\d.]+(?:e[-+]?\d+)?)\s+[^\d\s]\S*$/i

export function parseFormula(text: string, ownVariables: string[] = []): Formula {
  const [leftText, rightText, ...remainder] = text.split('=')
  if (leftText === undefined || rightText === undefined || remainder.length > 0) {
    throw new Error(translate('Write one equation with =, such as v = d / t'))
  }
  const [left, right] = [leftText, rightText].map((side) =>
    parseExpression(side, ownVariables),
  ) as [Expression, Expression]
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
      .map(([name = '', value = '']) => [name, parseValue(value)] as const)
      .filter(([name, value]) => name !== '' && Number.isFinite(value)),
  )
}

export function solveFormula(
  { calculateDifference }: Formula,
  unknownVariable: string,
  knownValues: VariableValues,
): number | undefined {
  return findRoot((value) => calculateDifference({ ...knownValues, [unknownVariable]: value }))
}

function parseValue(text: string): number {
  const measuredNumber = valueWithUnit.exec(text)?.[1]
  const calculation = attempt(() => parseExpression(measuredNumber ?? text))
  return calculation.status === 'succeeded' && calculation.value.variables.length === 0
    ? calculation.value.evaluate({})
    : Number.NaN
}
