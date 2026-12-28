import type { CloudSettings } from './cloud_settings'

export type CloudForces = {
  spacing: number
  relatedPull: number
  groupPush: number
  groupTie: number
  unrelatedPush: number
  groupHold: number
  keptSpeed: number
}

export function describeForces(settings: CloudSettings): CloudForces {
  return {
    spacing: 0.65 * 2.35 ** (settings.space / 100),
    relatedPull: 0.3 * 11 ** (settings.pullBetweenRelated / 100),
    groupPush: 1.1 * 1.8 ** (settings.pushBetweenGroups / 50 - 1),
    groupTie: 0.4 + (1.2 * settings.pullBetweenRelated) / 100,
    unrelatedPush: 0.45 * 4.94 ** 0.75 * 2 ** (settings.pushBetweenUnrelated / 50 - 1),
    groupHold: 1.7 * 4 ** (settings.holdGroupsTogether / 50 - 1),
    keptSpeed: 0.74 + 0.2 * (settings.movement / 100) ** 0.515,
  }
}
