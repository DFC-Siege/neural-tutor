export type LessonToolKind =
  | 'function_plot'
  | 'matrix_multiplication'
  | 'formula'
  | 'chemical_equation'

export type LessonTool = { kind: LessonToolKind; inputs: string[]; task: string }

export const toolNames: Record<LessonToolKind, string> = {
  function_plot: 'Graphs',
  matrix_multiplication: 'Matrices',
  formula: 'Formula',
  chemical_equation: 'Chemical equation',
}

export const exampleInputs: Record<LessonToolKind, string[]> = {
  function_plot: ['a * x^2 + b'],
  matrix_multiplication: ['1, 2; 3, 4', '5, 6; 7, 8'],
  formula: ['v = d / t'],
  chemical_equation: ['H2 + O2 -> H2O'],
}
