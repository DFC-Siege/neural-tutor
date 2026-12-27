import { expect, test } from 'vitest'
import { balanceEquation, compareAtoms, parseEquation } from './chemistry/chemical_equation'
import { calculateMolarMass, countAtoms } from './chemistry/molecule'
import { parseExpression } from './expressions/expression'
import { parseFormula, parseKnownValues, solveFormula } from './expressions/formula'
import { describeCurve, fitPlotArea, listGridLines } from './expressions/plot'
import { calculateDeterminant, multiplyMatrices, parseMatrix } from './matrices/matrix'

test('expressions find their variables and refuse everything else', () => {
  const expression = parseExpression('a * sin(x) + pi')
  expect(expression.variables.sort()).toEqual(['a', 'x'])
  expect(expression.evaluate({ a: 2, x: Math.PI / 2 })).toBeCloseTo(2 + Math.PI)
  for (const text of [
    'import(x)',
    'x = 2',
    '[1, 2]',
    'f(x) = x',
    'x.constructor',
    'x!',
    'x | 2',
    '"a"',
    'toString(x)',
  ]) {
    expect(() => parseExpression(text)).toThrow()
  }
})

test.each([
  ['E = m * c^2', 'E', { m: 2, c: 3 }, 18],
  ['p * V = n * R * T', 'T', { p: 101325, V: 0.0224, n: 1, R: 8.314 }, 272.99],
  ['c^2 = a^2 + b^2', 'c', { a: 3, b: 4 }, 5],
  ['F = G * m / r^2', 'r', { F: 9.8, G: 6.674e-11, m: 5.97e24 }, 6.3763e6],
  ['N = N0 * exp(-k * t)', 't', { N: 50, N0: 100, k: 0.1 }, 6.9315],
  ['v = d / t', 't', { v: 20, d: 100 }, 5],
  ['P = s * A * T^4', 'T', { P: 459.27, s: 5.67e-8, A: 1 }, 300],
  ['pH = -log10(H)', 'H', { pH: 7 }, 1e-7],
  ['E = h * c / l', 'l', { E: 3.973e-19, h: 6.626e-34, c: 2.998e8 }, 5e-7],
  ['L = 10 * log10(I / I0)', 'I0', { L: 60, I: 1e-6 }, 1e-12],
  ['E = V * e', 'E', { V: 2, e: 1.602e-19 }, 3.204e-19],
])('%s is solved for %s', (text, unknown, knownValues, expected) => {
  const solution =
    solveFormula(parseFormula(text, Object.keys(knownValues)), unknown, knownValues) ?? Number.NaN
  expect(Math.abs(Math.abs(solution) / expected - 1)).toBeLessThan(1e-3)
})

test('formulas without a solution stay unsolved', () => {
  expect(parseFormula('y = x').formattedText).toBe('y = x')
  expect(solveFormula(parseFormula('y = x^2'), 'x', { y: -4 })).toBeUndefined()
  expect(solveFormula(parseFormula('y = x - x'), 'x', { y: 0 })).toBeUndefined()
  expect(solveFormula(parseFormula('y = x / (x + 1)'), 'x', { y: 1 })).toBeUndefined()
  expect(solveFormula(parseFormula('y = 1 / x'), 'x', { y: 0 })).toBeUndefined()
  expect(solveFormula(parseFormula('d = 0.5 * g * t^2'), 't', { d: 0, g: 9.8 })).toBe(0)
  expect(parseKnownValues(['R = 8.314 J/K', 'T =', 'G = 6.674 * 10^-11', 'x = 8,314'])).toEqual({
    R: 8.314,
    G: expect.closeTo(6.674e-11, 20),
  })
})

test('curves are interrupted where a function has no value', () => {
  const area = { left: -10, right: 10, bottom: -10, top: 10 }
  const path = describeCurve((x) => 1 / x, area, 100, 100)
  expect(path.match(/M/g)).toHaveLength(2)
  expect(describeCurve(Math.tan, area, 100, 100).match(/M/g)).toHaveLength(7)
  expect(describeCurve((x) => 1000 * x, area, 100, 100).match(/M/g)).toHaveLength(1)
  expect(listGridLines(-10, 10)).toEqual([-10, -5, 0, 5, 10])
  expect(fitPlotArea([(x) => x ** 3], -10, 10).top).toBeGreaterThan(700)
})

test('matrices are multiplied row by column', () => {
  const product = multiplyMatrices(parseMatrix('1, 2; 3, 4'), parseMatrix('5, 6; 7, 8'))
  expect(product).toEqual([
    [19, 22],
    [43, 50],
  ])
  expect(calculateDeterminant(parseMatrix('2 0 1; 1 3 2; 1 1 1'))).toBe(0)
  expect(() => multiplyMatrices(parseMatrix('1, 2'), parseMatrix('1, 2'))).toThrow()
  expect(() => parseMatrix('1, 2; 3')).toThrow()
  expect(() => parseMatrix('1,,3')).toThrow()
})

test('atoms are counted inside groups', () => {
  expect(Object.fromEntries(countAtoms('Ca(OH)2'))).toEqual({ Ca: 1, O: 2, H: 2 })
  expect(calculateMolarMass('H2O')).toBeCloseTo(18.015)
  for (const formula of ['Xx2', 'Ca(OH', 'h2o', '']) {
    expect(() => countAtoms(formula)).toThrow()
  }
})

test.each([
  ['H2 + O2 -> H2O', [2, 1, 2]],
  ['Al + O2 → Al2O3', [4, 3, 2]],
  ['C3H8 + O2 -> CO2 + H2O', [1, 5, 3, 4]],
  ['Fe2(SO4)3 + KOH -> K2SO4 + Fe(OH)3', [1, 6, 3, 2]],
  ['KMnO4 + HCl -> KCl + MnCl2 + H2O + Cl2', [2, 16, 2, 2, 8, 5]],
  ['H2+O2 -> H2O', [2, 1, 2]],
  ['H2 -> O2', undefined],
])('%s is balanced', (text, expected) => {
  const equation = parseEquation(text)
  const coefficients = balanceEquation(equation)
  expect(coefficients).toEqual(expected)
  if (coefficients !== undefined) {
    expect(compareAtoms(equation, coefficients).every((e) => e.before === e.after)).toBe(true)
  }
})

test('charges are refused instead of ignored', () => {
  for (const text of ['Zn + H+ -> Zn2+ + H2', 'Fe³⁺ + O2 -> FeO']) {
    expect(() => parseEquation(text)).toThrow('Charges')
  }
})
