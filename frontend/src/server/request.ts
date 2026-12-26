export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'DELETE'

export class ServerError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message)
  }
}

let handleUnauthorizedResponse = () => {}

export function onUnauthorizedResponse(handler: () => void) {
  handleUnauthorizedResponse = handler
}

export async function sendRequest<ResponseBody>(
  method: HttpMethod,
  path: string,
  body?: unknown,
): Promise<ResponseBody> {
  const response = await fetch(`/api${path}`, {
    method,
    headers: { 'Content-Type': 'application/json' },
    ...(body === undefined ? {} : { body: JSON.stringify(body) }),
  })
  if (response.status === 401) {
    handleUnauthorizedResponse()
  }
  if (!response.ok) {
    throw new ServerError(response.status, await readErrorMessage(response))
  }
  if (response.status === 204) {
    return undefined as ResponseBody
  }
  return response.json()
}

export function describeError(error: unknown): string {
  return error instanceof ServerError ? error.message : 'The server could not be reached'
}

async function readErrorMessage(response: Response): Promise<string> {
  try {
    const body: { message: string } = await response.json()
    return body.message
  } catch {
    return 'Something went wrong'
  }
}
