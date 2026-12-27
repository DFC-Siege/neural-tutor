import { translate } from '../../localization/translate'
import { atomicWeights } from './atomic_weights'

export type AtomCounts = Map<string, number>

export function countAtoms(formula: string): AtomCounts {
  const groups: AtomCounts[] = [new Map()]
  const tokens = formula.matchAll(/([A-Z][a-z]?)(\d*)|([([])|([)\]])(\d*)|(.)/g)
  for (const [, element, elementCount, opening, closing, groupCount] of tokens) {
    if (element !== undefined) {
      if (!(element in atomicWeights)) {
        throw new Error(translate('{element} is not an element', { element }))
      }
      addAtoms(groups.at(-1), new Map([[element, 1]]), Number(elementCount || 1))
    } else if (opening !== undefined) {
      groups.push(new Map())
    } else if (closing !== undefined && groups.length > 1) {
      const group = groups.pop() ?? new Map()
      addAtoms(groups.at(-1), group, Number(groupCount || 1))
    } else {
      throw new Error(translate('“{formula}” is not a formula such as H2O or Ca(OH)2', { formula }))
    }
  }
  const [atoms] = groups
  if (atoms === undefined || atoms.size === 0 || groups.length > 1) {
    throw new Error(translate('“{formula}” is not complete', { formula }))
  }
  return atoms
}

export function calculateMolarMass(formula: string): number {
  return [...countAtoms(formula)].reduce(
    (mass, [element, count]) => mass + (atomicWeights[element] ?? 0) * count,
    0,
  )
}

function addAtoms(target: AtomCounts | undefined, atoms: AtomCounts, multiplier: number) {
  for (const [element, count] of atoms) {
    target?.set(element, (target.get(element) ?? 0) + count * multiplier)
  }
}
