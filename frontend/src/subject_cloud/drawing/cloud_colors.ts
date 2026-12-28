import { readColor } from '../../appearance/color'
import { calculateLuminance } from '../../appearance/contrast'
import type { CloudTopic, SubjectMap } from '../map/subject_map'
import {
  convertToOklab,
  formatHexColor,
  mixColors,
  parseHexColor,
  type Oklab,
  type Rgb,
} from './oklab'

export type TopicColor = { rgb: Rgb; hex: string; oklab: Oklab; line: string }

export type CloudColors = {
  brightness: 'light' | 'dark'
  background: string
  content: string
  accent: string
  topics: ReadonlyMap<CloudTopic, TopicColor>
}

const groupColors = [
  '#3987e5',
  '#d95926',
  '#199e70',
  '#c98500',
  '#d55181',
  '#008300',
  '#9085e9',
  '#16a3b8',
  '#b8433a',
  '#8f9a1c',
  '#b257c9',
]
const strongestShade = 0.38
const lineShare = 0.42
const darkestLightBackground = 0.4

export function readCloudColors(map: SubjectMap): CloudColors {
  const background = readColor('background')
  const content = readColor('content')
  const topics = new Map<CloudTopic, TopicColor>()
  map.groups.forEach((group, index) => {
    const color = parseHexColor(groupColors[index % groupColors.length] ?? content)
    topics.set(group, describeColor(color, content))
    const subtopics = map.topics.filter(({ parent }) => parent === group)
    subtopics.forEach((subtopic, position) => {
      const shade = subtopics.length < 2 ? 0 : (position / (subtopics.length - 1)) * 2 - 1
      const target = parseHexColor(shade < 0 ? background : content)
      const shaded = mixColors(color, target, Math.abs(shade) * strongestShade)
      topics.set(subtopic, describeColor(shaded, content))
    })
  })
  return {
    brightness: calculateLuminance(background) > darkestLightBackground ? 'light' : 'dark',
    background,
    content,
    accent: readColor('accent'),
    topics,
  }
}

function describeColor(rgb: Rgb, content: string): TopicColor {
  return {
    rgb,
    hex: formatHexColor(rgb),
    oklab: convertToOklab(rgb),
    line: formatHexColor(mixColors(rgb, parseHexColor(content), lineShare)),
  }
}
