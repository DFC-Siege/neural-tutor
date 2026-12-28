import type { SubjectMap } from '../map/subject_map'
import { cloudSettingNames, type CloudSettings } from '../settings/cloud_settings'
import type { KnownHomes } from './cloud_layout'

const storageKey = 'subject_cloud_homes'

type SavedHome = { topics: string; x: number; y: number }
type SavedHomes = { settings: string; homes: Record<string, SavedHome> }

export function loadHomes(map: SubjectMap, settings: CloudSettings): KnownHomes {
  const saved = readSavedHomes()
  if (saved === undefined || saved.settings !== describeLayoutSettings(settings)) {
    return new Map()
  }
  return new Map(
    map.subjects.flatMap(({ id, topics }) => {
      const home = saved.homes[id]
      return home !== undefined && home.topics === describeTopics(topics)
        ? [[id, { x: home.x, y: home.y }]]
        : []
    }),
  )
}

export function saveHomes(map: SubjectMap, settings: CloudSettings) {
  const homes = Object.fromEntries(
    map.subjects.map(({ id, topics, home }) => [id, { topics: describeTopics(topics), ...home }]),
  )
  const saved: SavedHomes = { settings: describeLayoutSettings(settings), homes }
  localStorage.setItem(storageKey, JSON.stringify(saved))
}

function readSavedHomes(): SavedHomes | undefined {
  try {
    return JSON.parse(localStorage.getItem(storageKey) ?? 'null') ?? undefined
  } catch {
    return undefined
  }
}

function describeTopics(topics: { id: string }[]): string {
  return topics.map(({ id }) => id).join()
}

export function describeLayoutSettings(settings: CloudSettings): string {
  return cloudSettingNames
    .filter((name) => name !== 'movement')
    .map((name) => settings[name])
    .join()
}
