export type Exercise =
  | { kind: 'multiple_choice'; question: string; options: string[] }
  | { kind: 'short_answer'; question: string }
  | { kind: 'calculation'; question: string; unit: string }
  | { kind: 'ordering'; question: string; items: string[] }
  | { kind: 'matching'; question: string; items: string[]; matches: string[] }
  | { kind: 'open'; question: string }

export type ExerciseAnswer =
  | { kind: 'multiple_choice'; selected_option: number }
  | { kind: 'short_answer'; answer: string }
  | { kind: 'calculation'; value: number }
  | { kind: 'ordering'; items: string[] }
  | { kind: 'matching'; matches: string[] }
  | { kind: 'open'; answer: string }

export type Verdict = 'correct' | 'partly_correct' | 'incorrect'

export type Grade = { verdict: Verdict; feedback: string }
