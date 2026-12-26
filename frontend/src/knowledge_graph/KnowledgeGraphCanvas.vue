<script setup lang="ts">
import cytoscape, { type Core, type LayoutOptions } from 'cytoscape'
import fcose, { type FcoseLayoutOptions } from 'cytoscape-fcose'
import { onBeforeUnmount, onMounted, useTemplateRef, watch } from 'vue'
import { buildGraphElements } from './graph_elements'
import { buildGraphStyles } from './graph_styles'
import type { KnowledgeOverview } from './knowledge_overview'

cytoscape.use(fcose)

const fittingPadding = 50
const maximumFittingZoom = 1.3

const props = defineProps<{ overview: KnowledgeOverview; selectedSubjectId: string | undefined }>()
const emit = defineEmits<{ selectSubject: [subjectId: string] }>()

const container = useTemplateRef('container')
const colorScheme = window.matchMedia('(prefers-color-scheme: dark)')
const resizeObserver = new ResizeObserver(adaptToContainerSize)
let graph: Core | undefined

onMounted(() => {
  graph = cytoscape({
    container: container.value,
    style: buildGraphStyles(),
    maxZoom: 2.5,
    minZoom: 0.1,
  })
  graph.on('tap', 'node.subject', (event) => emit('selectSubject', event.target.id()))
  colorScheme.addEventListener('change', applyColorScheme)
  showOverview()
  if (container.value !== null) {
    resizeObserver.observe(container.value)
  }
})

onBeforeUnmount(() => {
  resizeObserver.disconnect()
  colorScheme.removeEventListener('change', applyColorScheme)
  graph?.destroy()
})

watch(() => props.overview, showOverview)
watch(() => props.selectedSubjectId, highlightSelectedSubject)

function applyColorScheme() {
  graph?.style(buildGraphStyles())
}

function showOverview() {
  if (graph === undefined) {
    return
  }
  graph.elements().remove()
  graph.add(buildGraphElements(props.overview))
  const layout = {
    name: 'fcose',
    animate: false,
    nodeDimensionsIncludeLabels: true,
    idealEdgeLength: () => 100,
    nodeSeparation: 120,
  } satisfies FcoseLayoutOptions
  graph.layout(layout as LayoutOptions).run()
  fitGraph()
  highlightSelectedSubject()
}

function fitGraph() {
  if (graph === undefined) {
    return
  }
  graph.fit(undefined, fittingPadding)
  if (graph.zoom() > maximumFittingZoom) {
    graph.zoom(maximumFittingZoom)
    graph.center()
  }
}

function adaptToContainerSize() {
  if (graph === undefined) {
    return
  }
  graph.resize()
  const selectedNode = graph.nodes('.selected').first()
  if (selectedNode.empty()) {
    return
  }
  const { x, y } = selectedNode.renderedPosition()
  const isVisible = x >= 0 && x <= graph.width() && y >= 0 && y <= graph.height()
  if (!isVisible) {
    graph.center(selectedNode)
  }
}

function highlightSelectedSubject() {
  graph?.nodes('.selected').removeClass('selected')
  if (props.selectedSubjectId !== undefined) {
    graph?.getElementById(props.selectedSubjectId).addClass('selected')
  }
}
</script>

<template>
  <div ref="container" class="graph-canvas" role="img" aria-label="Graph of your subjects"></div>
</template>

<style scoped>
.graph-canvas {
  flex: 1;
  min-width: 0;
}
</style>
