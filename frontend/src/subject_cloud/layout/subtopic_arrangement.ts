import { rateBond } from '../map/relatedness'
import type { CloudTopic } from '../map/subject_map'

const steps = 400
const startDistance = 60

export function arrangeSubtopics(subtopics: CloudTopic[], group: CloudTopic) {
  subtopics.forEach((subtopic, index) => {
    const angle = (index / subtopics.length) * 2 * Math.PI
    subtopic.anchor = {
      x: group.anchor.x + Math.cos(angle) * startDistance,
      y: group.anchor.y + Math.sin(angle) * startDistance,
    }
  })
  const pairs = subtopics.flatMap((first, index) =>
    subtopics.slice(index + 1).map((second) => {
      const bond = rateBond(first, second)
      const smallestSize = Math.min(first.members.length, second.members.length)
      const sharedPart = bond / (bond + smallestSize * 0.6)
      const distance = (first.radius + second.radius) * (0.86 - 0.12 * sharedPart)
      return { first, second, distance, attraction: bond ? Math.min(1, 0.15 + bond * 0.12) : 0.03 }
    }),
  )
  for (let step = 0; step < steps; step++) {
    const heat = (1 - step / steps) * 0.5
    for (const { first, second, distance, attraction } of pairs) {
      const horizontal = second.anchor.x - first.anchor.x
      const vertical = second.anchor.y - first.anchor.y
      const current = Math.hypot(horizontal, vertical) || 1
      const strength = current > distance ? attraction : 1
      const shift = ((current - distance) / current) * strength * heat * 0.5
      first.anchor.x += horizontal * shift
      first.anchor.y += vertical * shift
      second.anchor.x -= horizontal * shift
      second.anchor.y -= vertical * shift
    }
    for (const { anchor } of subtopics) {
      anchor.x += (group.anchor.x - anchor.x) * 0.015
      anchor.y += (group.anchor.y - anchor.y) * 0.015
    }
  }
}
