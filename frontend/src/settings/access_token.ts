import { sendRequest } from '../server/request'

export type AccessToken = { id: string; name: string }

export function loadAccessTokens() {
  return sendRequest<AccessToken[]>('GET', '/access-tokens')
}

export function createAccessToken(name: string) {
  return sendRequest<{ token: string }>('POST', '/access-tokens', { name })
}

export function deleteAccessToken(tokenId: string) {
  return sendRequest<void>('DELETE', `/access-tokens/${tokenId}`)
}
