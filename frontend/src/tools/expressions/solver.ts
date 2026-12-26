type Measurement = (value: number) => number

const smallestExponent = -40
const largestExponent = 40
const stepsPerPowerOfTen = 8
const maximumHalvings = 200

const positiveCandidates = Array.from(
  { length: (largestExponent - smallestExponent) * stepsPerPowerOfTen + 1 },
  (_, step) => 10 ** (smallestExponent + step / stepsPerPowerOfTen),
)

export function findRoot(measure: Measurement): number | undefined {
  return (
    findRootAmong(measure, positiveCandidates) ??
    findRootAtZero(measure) ??
    findRootAmong(
      measure,
      positiveCandidates.map((candidate) => -candidate),
    )
  )
}

function findRootAtZero(measure: Measurement): number | undefined {
  return measure(0) === 0 && measure(1) !== 0 ? 0 : undefined
}

function findRootAmong(measure: Measurement, candidates: number[]): number | undefined {
  const differences = candidates.map(measure)
  for (let index = 1; index < candidates.length - 1; index += 1) {
    const [candidate, next] = [candidates[index] ?? 0, candidates[index + 1] ?? 0]
    const [previousDifference, difference, nextDifference] = [
      differences[index - 1] ?? Number.NaN,
      differences[index] ?? Number.NaN,
      differences[index + 1] ?? Number.NaN,
    ]
    if (difference === 0 && previousDifference * nextDifference !== 0) {
      return candidate
    }
    if (hasOppositeSigns(difference, nextDifference)) {
      const root = narrowDown(measure, candidate, next)
      const largestDifference = Math.min(Math.abs(difference), Math.abs(nextDifference))
      if (Math.abs(measure(root)) < largestDifference) {
        return root
      }
    }
  }
  return undefined
}

function narrowDown(measure: Measurement, start: number, end: number): number {
  let [low, high] = [start, end]
  const startDifference = measure(start)
  for (let step = 0; step < maximumHalvings; step += 1) {
    const middle = (low + high) / 2
    const difference = measure(middle)
    if (difference === 0 || middle === low || middle === high) {
      return middle
    }
    if (hasOppositeSigns(startDifference, difference)) {
      high = middle
    } else {
      low = middle
    }
  }
  return (low + high) / 2
}

function hasOppositeSigns(first: number, second: number): boolean {
  return (first > 0 && second < 0) || (first < 0 && second > 0)
}
