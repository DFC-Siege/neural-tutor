import type { StylesheetJson } from 'cytoscape'

export function readColor(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

export function buildGraphStyles(): StylesheetJson {
  const accentColor = readColor('--color-accent')
  const textColor = readColor('--color-content')
  const mutedColor = readColor('--color-muted')
  const highlightColor = readColor('--color-highlight')
  const surfaceColor = readColor('--color-surface')

  return [
    {
      selector: 'node.subject',
      style: {
        label: 'data(label)',
        color: textColor,
        'font-size': 12,
        'text-valign': 'bottom',
        'text-margin-y': 6,
        'text-wrap': 'wrap',
        'text-max-width': '110px',
        width: 26,
        height: 26,
        'background-color': accentColor,
        'border-width': 2,
        'border-color': accentColor,
      },
    },
    {
      selector: 'node.discovered',
      style: {
        width: 18,
        height: 18,
        'background-color': surfaceColor,
        'border-style': 'dashed',
      },
    },
    {
      selector: 'node.selected',
      style: { 'underlay-color': accentColor, 'underlay-opacity': 0.3, 'underlay-padding': 9 },
    },
    {
      selector: 'node.category',
      style: {
        label: 'data(label)',
        color: mutedColor,
        'font-size': 11,
        'text-valign': 'top',
        'text-margin-y': -4,
        shape: 'round-rectangle',
        padding: '18px',
        'background-color': mutedColor,
        'background-opacity': 0.06,
        'border-width': 1,
        'border-color': mutedColor,
        'border-opacity': 0.3,
        'text-events': 'yes',
      },
    },
    {
      selector: 'node.collapsed',
      style: {
        'text-valign': 'center',
        'text-margin-y': 0,
        color: textColor,
        width: 130,
        height: 20,
        'text-wrap': 'ellipsis',
        'text-max-width': '150px',
        'background-opacity': 0.2,
      },
    },
    {
      selector: 'node.bookmarked',
      style: {
        color: highlightColor,
        'border-color': highlightColor,
        'border-width': 4,
        'border-opacity': 1,
      },
    },
    {
      selector: 'edge',
      style: {
        width: 1.5,
        'line-color': mutedColor,
        'target-arrow-color': mutedColor,
        'target-arrow-shape': 'triangle',
        'arrow-scale': 0.8,
        'curve-style': 'bezier',
        opacity: 0.6,
      },
    },
    { selector: 'edge.related_to', style: { 'target-arrow-shape': 'none', 'line-style': 'dashed' } },
  ]
}
