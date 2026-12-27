import { translate } from '../../localization/translate'
import { countAtoms } from './molecule'

export type ChemicalEquation = { reactants: string[]; products: string[] }

export type ElementBalance = { element: string; before: number; after: number }

const chargePattern = /[⁺⁻^]|[^\s+]\+(\s|$)/

export function parseEquation(text: string): ChemicalEquation {
  if (chargePattern.test(text)) {
    throw new Error(translate('Charges are not supported, use neutral molecules'))
  }
  const sides = text.normalize('NFKC').split(/->|→|⟶|=/)
  const [reactants, products] = sides.map((side) =>
    side
      .split('+')
      .map((molecule) => molecule.trim().replace(/^\d+\s*/, ''))
      .filter((molecule) => molecule !== ''),
  )
  if (sides.length !== 2 || !reactants?.length || !products?.length) {
    throw new Error(translate('Write an equation such as H2 + O2 -> H2O'))
  }
  return { reactants, products }
}

export function compareAtoms(
  { reactants, products }: ChemicalEquation,
  coefficients: number[],
): ElementBalance[] {
  const molecules = [...reactants, ...products].map(countAtoms)
  const elements = new Set(molecules.flatMap((atoms) => [...atoms.keys()]))
  const countElement = (element: string, start: number, end: number) =>
    molecules
      .slice(start, end)
      .reduce(
        (sum, atoms, index) => sum + (atoms.get(element) ?? 0) * (coefficients[start + index] ?? 0),
        0,
      )
  return [...elements].map((element) => ({
    element,
    before: countElement(element, 0, reactants.length),
    after: countElement(element, reactants.length, molecules.length),
  }))
}

export function balanceEquation({ reactants, products }: ChemicalEquation): number[] | undefined {
  const molecules = [...reactants, ...products].map(countAtoms)
  const elements = [...new Set(molecules.flatMap((atoms) => [...atoms.keys()]))]
  const rows = elements.map((element) =>
    molecules.map(
      (atoms, index) => (atoms.get(element) ?? 0) * (index < reactants.length ? 1 : -1),
    ),
  )
  const pivotColumns = eliminate(rows, molecules.length)
  const freeColumns = molecules.map((_, column) => column).filter((c) => !pivotColumns.includes(c))
  const [freeColumn] = freeColumns
  if (freeColumn === undefined || freeColumns.length !== 1) {
    return undefined
  }
  const pivotValues = pivotColumns.map((column, row) => Math.abs(rows[row]?.[column] ?? 1))
  const scale = pivotValues.reduce(findLeastCommonMultiple, 1)
  const coefficients = molecules.map((_, column) => {
    const row = pivotColumns.indexOf(column)
    return row === -1
      ? scale
      : (-(rows[row]?.[freeColumn] ?? 0) * scale) / (rows[row]?.[column] ?? 1)
  })
  const divisor = coefficients.map(Math.abs).reduce(findGreatestCommonDivisor)
  const smallestCoefficients = coefficients.map((coefficient) => coefficient / divisor)
  return smallestCoefficients.every((coefficient) => coefficient > 0)
    ? smallestCoefficients
    : undefined
}

function eliminate(rows: number[][], columnCount: number): number[] {
  const pivotColumns: number[] = []
  for (let column = 0; column < columnCount; column += 1) {
    const pivotIndex = pivotColumns.length
    const foundIndex = rows.findIndex((row, index) => index >= pivotIndex && row[column] !== 0)
    const pivotRow = rows[foundIndex]
    if (pivotRow === undefined) {
      continue
    }
    rows.splice(foundIndex, 1)
    rows.splice(pivotIndex, 0, pivotRow)
    pivotColumns.push(column)
    const pivot = pivotRow[column] ?? 1
    rows.forEach((row, index) => {
      const factor = row[column] ?? 0
      if (index !== pivotIndex && factor !== 0) {
        rows[index] = simplifyRow(
          row.map((value, position) => value * pivot - (pivotRow[position] ?? 0) * factor),
        )
      }
    })
  }
  return pivotColumns
}

function simplifyRow(row: number[]): number[] {
  const divisor = row.map(Math.abs).reduce(findGreatestCommonDivisor, 0)
  return divisor === 0 ? row : row.map((value) => value / divisor)
}

function findGreatestCommonDivisor(first: number, second: number): number {
  return second === 0 ? first : findGreatestCommonDivisor(second, first % second)
}

function findLeastCommonMultiple(first: number, second: number): number {
  return (first * second) / findGreatestCommonDivisor(first, second)
}
