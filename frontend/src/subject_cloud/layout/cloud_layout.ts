import { findGroup, type CloudSubject, type Point, type SubjectMap } from '../map/subject_map'
import type { CloudForces } from '../settings/cloud_forces'
import { arrangeGroups, findMiddle, relateGroups, type ScreenShape } from './group_arrangement'
import { linkIntoOneShape } from './spanning_links'
import { arrangeSubjects } from './subject_arrangement'
import { findDestination, findStart } from './subject_destination'
import { arrangeSubtopics } from './subtopic_arrangement'

export type KnownHomes = ReadonlyMap<string, Point>

const smallestKnownShare = 0.8

export function layOutCloud(
  map: SubjectMap,
  forces: CloudForces,
  screenShape: ScreenShape,
  knownHomes: KnownHomes,
) {
  for (const topic of map.topics) {
    const size = Math.max(1, topic.mainMembers.length)
    topic.radius = ((map.isSmall ? 50 : 46) * Math.sqrt(size) + 24) * forces.spacing
  }
  const knownSubjects = restoreHomes(map, knownHomes)
  const newSubjects = new Set(map.subjects.filter((subject) => !knownSubjects.has(subject)))
  const relations =
    knownSubjects.size > 0
      ? relateGroups(map.groups, forces)
      : arrangeTopics(map, forces, screenShape)
  if (newSubjects.size > 0) {
    const destinations = map.subjects.map((subject) => {
      const destination = findDestination(subject)
      if (newSubjects.has(subject)) {
        const start = findKnownNeighbor(subject, knownSubjects) ?? destination.point
        subject.home = findStart(subject, start, destination.reach)
      }
      return destination
    })
    arrangeSubjects(map, destinations, relations, forces, newSubjects)
  }
  for (const group of map.groups) {
    group.links = linkIntoOneShape(group.mainMembers, map.connections)
  }
  for (const subject of map.subjects) {
    subject.position = { ...subject.home }
  }
  updateCenters(map)
}

export function updateCenters(map: SubjectMap) {
  for (const topic of map.topics) {
    const subjects = topic.mainMembers.length > 0 ? topic.mainMembers : topic.members
    topic.center = findMiddle(subjects.map(({ position }) => position))
  }
}

function restoreHomes(map: SubjectMap, knownHomes: KnownHomes): ReadonlySet<CloudSubject> {
  const known = new Set(map.subjects.filter(({ id }) => knownHomes.has(id)))
  const coversGroups = map.groups.every(
    (group) =>
      group.mainMembers.length === 0 || group.mainMembers.some((subject) => known.has(subject)),
  )
  if (!coversGroups || known.size < map.subjects.length * smallestKnownShare) {
    return new Set()
  }
  for (const subject of known) {
    subject.home = { ...(knownHomes.get(subject.id) ?? subject.home) }
  }
  for (const topic of [...map.groups, ...map.topics.filter(({ parent }) => parent !== null)]) {
    const members = topic.mainMembers.length > 0 ? topic.mainMembers : topic.members
    const homes = members.filter((subject) => known.has(subject)).map(({ home }) => home)
    topic.anchor = homes.length > 0 ? findMiddle(homes) : { ...(topic.parent ?? topic).anchor }
  }
  return known
}

function arrangeTopics(map: SubjectMap, forces: CloudForces, screenShape: ScreenShape) {
  const relations = arrangeGroups(map.groups, forces, screenShape)
  for (const group of map.groups) {
    arrangeSubtopics(
      map.topics.filter(({ parent }) => parent === group),
      group,
    )
  }
  return relations
}

function findKnownNeighbor(
  subject: CloudSubject,
  knownSubjects: ReadonlySet<CloudSubject>,
): Point | undefined {
  const neighbors = [...subject.neighbors.keys()].filter((neighbor) => knownSubjects.has(neighbor))
  const inGroup = neighbors.find((neighbor) => findGroup(neighbor) === findGroup(subject))
  return (inGroup ?? neighbors[0])?.home
}
