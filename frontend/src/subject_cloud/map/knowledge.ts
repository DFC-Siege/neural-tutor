import type { SubjectProgress } from '../../knowledge_graph/knowledge_overview'
import type { MasteryLevel } from '../../knowledge_graph/mastery'

export type KnowledgeStage = 'unopened' | 'started' | 'learned'

const energies: Record<MasteryLevel, number> = {
  unfamiliar: 0.4,
  learning: 0.45,
  familiar: 0.6,
  proficient: 0.75,
  mastered: 0.85,
}
const startedEnergy = 0.45
const unopenedEnergy = 0.08

export function findStage(progress: SubjectProgress): KnowledgeStage {
  switch (progress.status) {
    case 'discovered':
      return 'unopened'
    case 'taught_elsewhere':
      return progress.place.kind === 'lesson' ? 'started' : 'unopened'
    case 'explored':
      return progress.mastery?.level === 'proficient' || progress.mastery?.level === 'mastered'
        ? 'learned'
        : 'started'
  }
}

export function rateEnergy(progress: SubjectProgress): number {
  if (progress.status === 'explored' && progress.mastery !== null) {
    return energies[progress.mastery.level]
  }
  return findStage(progress) === 'started' ? startedEnergy : unopenedEnergy
}
