<script setup lang="ts">
import cytoscape, { type Core } from 'cytoscape'
import { onBeforeUnmount, onMounted, useTemplateRef } from 'vue'
import { readColor } from '../knowledge_graph/graph_styles'
import type { Diagram } from './media'

const props = defineProps<{ diagram: Diagram; description: string }>()

const container = useTemplateRef('container')
let graph: Core | undefined

onMounted(() => {
  const textColor = readColor('--color-content')
  const lineColor = readColor('--color-muted')
  graph = cytoscape({
    container: container.value,
    userPanningEnabled: false,
    userZoomingEnabled: false,
    autoungrabify: true,
    elements: [
      ...props.diagram.boxes.map((label, index) => ({ data: { id: `box-${index}`, label } })),
      ...props.diagram.arrows.map(({ from_box, to_box, label }) => ({
        data: { source: `box-${from_box}`, target: `box-${to_box}`, label },
      })),
    ],
    style: [
      {
        selector: 'node',
        style: {
          label: 'data(label)',
          color: textColor,
          'font-size': 13,
          'text-wrap': 'wrap',
          'text-max-width': '110px',
          'text-valign': 'center',
          shape: 'round-rectangle',
          width: 130,
          height: 52,
          'background-color': readColor('--color-background'),
          'border-width': 1.5,
          'border-color': readColor('--color-accent'),
        },
      },
      {
        selector: 'edge',
        style: {
          label: 'data(label)',
          color: textColor,
          'font-size': 11,
          'text-background-color': readColor('--color-surface'),
          'text-background-opacity': 1,
          'text-background-padding': '2px',
          width: 1.5,
          'line-color': lineColor,
          'target-arrow-color': lineColor,
          'target-arrow-shape': 'triangle',
          'curve-style': 'bezier',
        },
      },
    ],
    layout: { name: 'breadthfirst', directed: true, spacingFactor: 1.2, padding: 12 },
  })
})

onBeforeUnmount(() => graph?.destroy())
</script>

<template>
  <div
    ref="container"
    class="h-96 rounded-control border border-border bg-surface"
    role="img"
    :aria-label="description"
  ></div>
</template>
