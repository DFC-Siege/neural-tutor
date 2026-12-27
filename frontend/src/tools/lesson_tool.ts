import type { TranslationKey } from '../localization/translate'

export type ToolSettings =
  | { kind: 'function_plot'; expressions: string[] }
  | { kind: 'matrix_multiplication'; first: string; second: string }
  | { kind: 'formula'; equation: string; known_values: string[] }
  | { kind: 'chemical_equation'; equation: string }

export type ToolKind = ToolSettings['kind']

export type SettingsOf<Kind extends ToolKind> = Extract<ToolSettings, { kind: Kind }>

export type LessonTool = ToolSettings & { task: string }

export const toolNames: Record<ToolKind, TranslationKey> = {
  function_plot: 'Graphs',
  matrix_multiplication: 'Matrices',
  formula: 'Formula',
  chemical_equation: 'Chemical equation',
}

export const toolDescriptions: Record<ToolKind, TranslationKey> = {
  function_plot: 'Draw functions and move their numbers with sliders.',
  matrix_multiplication: 'Multiply two matrices and see how every number is calculated.',
  formula: 'Calculate any unknown in a formula.',
  chemical_equation: 'Count atoms and balance an equation.',
}

export const exampleSettings: { [Kind in ToolKind]: SettingsOf<Kind> } = {
  function_plot: { kind: 'function_plot', expressions: ['a * x^2 + b'] },
  matrix_multiplication: {
    kind: 'matrix_multiplication',
    first: '1, 2; 3, 4',
    second: '5, 6; 7, 8',
  },
  formula: { kind: 'formula', equation: 'v = d / t', known_values: [] },
  chemical_equation: { kind: 'chemical_equation', equation: 'H2 + O2 -> H2O' },
}
