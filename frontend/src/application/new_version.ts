import type { Router } from 'vue-router'

const versionPattern = /<script[^>]*\ssrc="(\/assets\/[^"]+)"/

export function openNewVersions(router: Router) {
  let page: 'current' | 'outdated' = 'current'
  let typing: 'nothing typed' | 'typed' = 'nothing typed'

  async function check() {
    if (document.visibilityState === 'visible' && page === 'current') {
      page = await comparePageWithServer()
    }
    if (page === 'outdated' && typing === 'nothing typed') {
      window.location.reload()
    }
  }

  document.addEventListener('input', () => (typing = 'typed'))
  document.addEventListener('visibilitychange', () => void check())
  window.addEventListener('vite:preloadError', () => void check())
  router.beforeEach((destination, origin) => {
    if (page === 'outdated' && destination.path !== origin.path) {
      window.location.assign(destination.fullPath)
      return false
    }
  })
  router.afterEach((destination, origin) => {
    if (destination.path !== origin.path) {
      typing = 'nothing typed'
    }
  })
}

async function comparePageWithServer(): Promise<'current' | 'outdated'> {
  try {
    const response = await fetch('/', { cache: 'no-store' })
    const newestVersion = response.ok ? findVersion(await response.text()) : undefined
    const isOutdated =
      newestVersion !== undefined &&
      document.querySelector(`script[src="${newestVersion}"]`) === null
    return isOutdated ? 'outdated' : 'current'
  } catch {
    return 'current'
  }
}

export function findVersion(page: string): string | undefined {
  return versionPattern.exec(page)?.[1]
}
