import { translate } from '../../localization/translate'
import { parse, type MathNode } from 'mathjs/number'

export type VariableValues = Record<string, number>

export type Expression = {
  variables: string[]
  formattedText: string
  evaluate: (values: VariableValues) => number
}

const constants: VariableValues = { pi: Math.PI, e: Math.E }

const operators = ['+', '-', '*', '/', '^']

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

export function parseExpression(text: string, ownVariables: string[] = []): Expression {
  const root = parse(text)
  const variables = new Set<string>()
  root.traverse((node, path) => {
    checkNode(node)
    if (isVariable(node, path, ownVariables)) {
      variables.add(node.toString())
    }
  })
  const compiledExpression = root.compile()
  return {
    variables: [...variables],
    formattedText: root.toTex().trim(),
    evaluate: (values) =>
      Number(compiledExpression.evaluate({ ...constants, ...functions, ...values })),
  }
}

function checkNode(node: MathNode) {
  if (
    node.type === 'FunctionNode' &&
    !('fn' in node && Object.hasOwn(functions, String(node.fn)))
  ) {
    throw new Error(translate('Unknown function. Write a multiplication as a * (x + 1)'))
  }
  if (!isSupported(node)) {
    throw new Error(translate('Only numbers, letters, + - * / ^ and functions can be used'))
  }
}

function isSupported(node: MathNode): boolean {
  switch (node.type) {
    case 'ConstantNode':
      return 'value' in node && typeof node.value === 'number'
    case 'OperatorNode':
      return 'op' in node && operators.includes(String(node.op))
    default:
      return ['ParenthesisNode', 'FunctionNode', 'SymbolNode'].includes(node.type)
  }
}

function isVariable(node: MathNode, path: string, ownVariables: string[]): boolean {
  const name = node.toString()
  return (
    node.type === 'SymbolNode' &&
    path !== 'fn' &&
    (!Object.hasOwn(constants, name) || ownVariables.includes(name))
  )
}
