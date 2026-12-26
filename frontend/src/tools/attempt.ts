export type Attempt<Value> =
  | { status: 'succeeded'; value: Value }
  | { status: 'failed'; message: string }

export function attempt<Value>(calculate: () => Value): Attempt<Value> {
  try {
    return { status: 'succeeded', value: calculate() }
  } catch (error) {
    return { status: 'failed', message: error instanceof Error ? error.message : String(error) }
  }
}
