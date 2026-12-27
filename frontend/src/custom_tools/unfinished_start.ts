const storageKeyPrefix = 'starting-tool:'

export function rememberStart(startId: string) {
  localStorage.setItem(storageKeyPrefix + startId, '')
}

export function forgetStart(startId: string) {
  localStorage.removeItem(storageKeyPrefix + startId)
}

export function hasUnfinishedStart(startId: string) {
  return localStorage.getItem(storageKeyPrefix + startId) !== null
}
