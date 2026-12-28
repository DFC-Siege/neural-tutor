import {
  measureDistance,
  type CloudConnection,
  type CloudSubject,
  type SubjectPair,
} from '../map/subject_map'

const longestConnectionLink = 260

export function linkIntoOneShape(
  subjects: CloudSubject[],
  connections: CloudConnection[],
): SubjectPair[] {
  const included = new Set(subjects)
  const nearConnections = connections
    .filter(({ from, to }) => included.has(from) && included.has(to))
    .filter(({ from, to }) => measureDistance(from.home, to.home) < longestConnectionLink)
    .map(({ from, to }): SubjectPair => [from, to])
  return [...spanSubjects(subjects), ...nearConnections]
}

function spanSubjects([first, ...others]: CloudSubject[]): SubjectPair[] {
  if (first === undefined) {
    return []
  }
  const links: SubjectPair[] = []
  const nearest = new Map(
    others.map((subject) => [
      subject,
      { joined: first, distance: measureDistance(first.home, subject.home) },
    ]),
  )
  while (nearest.size > 0) {
    const [next, { joined }] = [...nearest].reduce((closest, candidate) =>
      candidate[1].distance < closest[1].distance ? candidate : closest,
    )
    links.push([joined, next])
    nearest.delete(next)
    for (const [subject, link] of nearest) {
      const distance = measureDistance(next.home, subject.home)
      if (distance < link.distance) {
        nearest.set(subject, { joined: next, distance })
      }
    }
  }
  return links
}
