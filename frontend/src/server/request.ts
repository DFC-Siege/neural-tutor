import { translate, translateIfKnown } from '../localization/translate'

export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'DELETE'

export class ReadableError extends Error {}

export class ServerError extends ReadableError {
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
  cancellation?: AbortSignal,
): Promise<ResponseBody> {
  const response = await fetch(`/api${path}`, {
    method,
    ...(body instanceof Blob
      ? { body }
      : {
          headers: { 'Content-Type': 'application/json' },
          ...(body === undefined ? {} : { body: JSON.stringify(body) }),
        }),
    ...(cancellation === undefined ? {} : { signal: cancellation }),
  })
  if (response.status === 401) {
    handleUnauthorizedResponse()
  }
  if (!response.ok) {
    throw new ServerError(response.status, await readErrorMessage(response))
  }
  const responseText = await response.text()
  return (responseText === '' ? undefined : JSON.parse(responseText)) as ResponseBody
}

export function sendWhileLeaving(method: HttpMethod, path: string, body: unknown) {
  const headers = { 'Content-Type': 'application/json' }
  void fetch(`/api${path}`, { method, headers, body: JSON.stringify(body), keepalive: true })
}

export function describeError(error: unknown): string {
  return error instanceof ReadableError
    ? error.message
    : translate('The server could not be reached')
}

async function readErrorMessage(response: Response): Promise<string> {
  try {
    const body: { message: string } = await response.json()
    return translateIfKnown(body.message)
  } catch {
    return translate('Something went wrong')
  }
}
