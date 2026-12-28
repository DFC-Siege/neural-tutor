import { expect, test } from 'vitest'
import { findGroup, buildSubjectMap, measureDistance, type SubjectMap } from '../map/subject_map'
import { describeForces } from '../settings/cloud_forces'
import { defaultCloudSettings, type CloudSettingName } from '../settings/cloud_settings'
import { createOverview, createSubject } from '../test_overview'
import { layOutCloud } from './cloud_layout'

const forces = describeForces(defaultCloudSettings)

function layOut(overview = createOverview(), usedForces = forces): SubjectMap {
  const map = buildSubjectMap(overview, 'Uncategorized')
  layOutCloud(map, usedForces, 'landscape', new Map())
  return map
}

function measureGroupDistance(map: SubjectMap, first: string, second: string): number {
  const [firstGroup, secondGroup] = [first, second].map((name) =>
    map.groups.find((group) => group.name === name),
  )
  return measureDistance(firstGroup!.center, secondGroup!.center)
}

test('related groups lie closer together than unrelated ones', () => {
  const map = layOut()
  const related = measureGroupDistance(map, 'maths', 'physics')
  for (const other of ['music', 'cooking']) {
    expect(measureGroupDistance(map, 'maths', other)).toBeGreaterThan(related)
  }
})

test('subjects never overlap, not even with extreme settings', () => {
  const extremes: [CloudSettingName, number][] = [
    ['space', 0],
    ['pullBetweenRelated', 100],
    ['holdGroupsTogether', 100],
  ]
  for (const [name, value] of extremes) {
    const map = layOut(createOverview(), describeForces({ ...defaultCloudSettings, [name]: value }))
    const distances = map.subjects.flatMap((first, index) =>
      map.subjects.slice(index + 1).map((second) => measureDistance(first.home, second.home)),
    )
    expect(Math.min(...distances)).toBeGreaterThan(40)
  }
})

test('a new subject lands near its relation and leaves the others in place', () => {
  const before = layOut()
  const overview = createOverview()
  overview.subjects.push(createSubject('new', ['music']))
  overview.connections.push({ from_subject_id: 'new', to_subject_id: 'music 1', kind: 'part_of' })
  const after = buildSubjectMap(overview, 'Uncategorized')
  const knownHomes = new Map(before.subjects.map(({ id, home }) => [id, home]))
  layOutCloud(after, forces, 'landscape', knownHomes)

  const newSubject = after.subjects.at(-1)!
  expect(after.subjects.slice(0, -1).map(({ home }) => home)).toEqual(
    before.subjects.map(({ home }) => home),
  )
  const { home } = after.subjects.find(({ id }) => id === 'music 1')!
  expect(measureDistance(newSubject.home, home)).toBeLessThan(findGroup(newSubject).radius * 1.5)
})

test('a map with a new group is laid out again', () => {
  const before = layOut()
  const overview = createOverview()
  overview.categories.push({ id: 'art', parent_category_id: null, name: 'art' })
  overview.subjects.push(createSubject('painting', ['art']))
  const after = buildSubjectMap(overview, 'Uncategorized')
  layOutCloud(
    after,
    forces,
    'landscape',
    new Map(before.subjects.map(({ id, home }) => [id, home])),
  )
  expect(after.subjects[0]?.home).not.toEqual(before.subjects[0]?.home)
})
