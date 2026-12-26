import { parse, type MathNode } from 'mathjs/number'

export type VariableValues = Record<string, number>

export type Expression = {
  variables: string[]
  formattedText: string
  evaluate: (values: VariableValues) => number
}

const constants: VariableValues = { pi: Math.PI, e: Math.E }

const functions: Record<string, (value: number) => number> = {
  sin: Math.sin,
  cos: Math.cos,
  tan: Math.tan,
  asin: Math.asin,
  acos: Math.acos,
  atan: Math.atan,
  sinh: Math.sinh,
  cosh: Math.cosh,
  tanh: Math.tanh,
  exp: Math.exp,
  ln: Math.log,
  log: Math.log,
  log10: Math.log10,
  log2: Math.log2,
  sqrt: Math.sqrt,
  cbrt: Math.cbrt,
  abs: Math.abs,
}

export function parseExpression(text: string): Expression {
  const root = parse(text)
  const variables = new Set<string>()
  root.traverse((node, path) => collectVariable(node, path, variables))
  const compiledExpression = root.compile()
  return {
    variables: [...variables],
    formattedText: root.toTex().trim(),
    evaluate: (values) => Number(compiledExpression.evaluate({ ...constants, ...functions, ...values })),
  }
}

function collectVariable(node: MathNode, path: string, variables: Set<string>) {
  switch (node.type) {
    case 'ConstantNode':
    case 'OperatorNode':
    case 'ParenthesisNode':
      return
    case 'FunctionNode':
      if (!('fn' in node) || !(String(node.fn) in functions)) {
        throw new Error('Unknown function. Write a multiplication as a * (x + 1)')
      }
      return
    case 'SymbolNode': {
      const name = node.toString()
      if (path !== 'fn' && !(name in constants)) {
        variables.add(name)
      }
      return
    }
    default:
      throw new Error('Only numbers, letters, + - * / ^ and functions can be used')
  }
}
