export type Matrix = number[][]

const maximumSize = 6

export function parseMatrix(text: string): Matrix {
  const rows = text
    .replace(/^\s*\[|\]\s*$/g, '')
    .split(/;|\n/)
    .filter((row) => row.trim() !== '')
    .map((row) =>
      row
        .trim()
        .split(/\s*,\s*|\s+/)
        .map(parseValue),
    )
  const columnCount = rows[0]?.length ?? 0
  const isValid = rows.every(
    (row) => row.length === columnCount && row.every((value) => Number.isFinite(value)),
  )
  if (!isValid || columnCount === 0) {
    throw new Error('Give every row the same number of values, such as 1, 2; 3, 4')
  }
  if (rows.length > maximumSize || columnCount > maximumSize) {
    throw new Error(`Use at most ${maximumSize} rows and columns`)
  }
  return rows
}

function parseValue(text: string): number {
  return text === '' ? Number.NaN : Number(text)
}

export function multiplyMatrices(first: Matrix, second: Matrix): Matrix {
  if (first[0]?.length !== second.length) {
    throw new Error(
      `The first matrix has ${first[0]?.length} columns, so the second needs ${first[0]?.length} rows`,
    )
  }
  return first.map((row) =>
    (second[0] ?? []).map((_, column) =>
      row.reduce((sum, value, index) => sum + value * (second[index]?.[column] ?? 0), 0),
    ),
  )
}

export function calculateDeterminant(matrix: Matrix): number | undefined {
  if (matrix.length !== matrix[0]?.length) {
    return undefined
  }
  const [firstRow, ...remainingRows] = matrix
  if (remainingRows.length === 0) {
    return firstRow?.[0]
  }
  return firstRow?.reduce((sum, value, column) => {
    const minor = remainingRows.map((row) => row.filter((_, index) => index !== column))
    const sign = column % 2 === 0 ? 1 : -1
    return sum + sign * value * (calculateDeterminant(minor) ?? 0)
  }, 0)
}
