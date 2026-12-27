<script setup lang="ts">
import { translate } from '../localization/translate'
import cytoscape, { type Css, type Core, type LayoutOptions } from 'cytoscape'
import fcose, { type FcoseLayoutOptions } from 'cytoscape-fcose'
import { onBeforeUnmount, onMounted, useTemplateRef, watch } from 'vue'
import { buildGraphElements, type GraphMarks } from './graph_elements'
import { buildGraphStyles } from './graph_styles'
import type { KnowledgeOverview } from './knowledge_overview'

cytoscape.use(fcose)

const fittingPadding = 50
const maximumFittingZoom = 1.3
const wheelSensitivity = 1.6
const focusAnimation = {
  duration: 180,
  easing: 'cubic-bezier(0.2, 0, 0, 1)' as Css.TransitionTimingFunction,
}

const props = defineProps<{ overview: KnowledgeOverview; marks: GraphMarks }>()
const emit = defineEmits<{
  selectSubject: [subjectId: string]
  toggleCategory: [categoryId: string]
}>()

const container = useTemplateRef('container')
const colorScheme = window.matchMedia('(prefers-color-scheme: dark)')
const resizeObserver = new ResizeObserver(() => graph?.resize())
let graph: Core | undefined

onMounted(() => {
  graph = cytoscape({
    container: container.value,
    style: buildGraphStyles(),
    maxZoom: 2.5,
    minZoom: 0.1,
    wheelSensitivity,
  })
  graph.on('tap', 'node.subject', (event) => emit('selectSubject', event.target.id()))
  graph.on('tap', 'node.category', (event) => emit('toggleCategory', event.target.id()))
  graph.on('mouseover', 'node', () => showCursor('pointer'))
  graph.on('mouseout', 'node', () => showCursor('default'))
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

watch(() => [props.overview, props.marks], showOverview)

function showCursor(cursor: 'pointer' | 'default') {
  if (container.value !== null) {
    container.value.style.cursor = cursor
  }
}

function focusSubject(subjectId: string) {
  const node = graph?.getElementById(subjectId)
  if (graph === undefined || node === undefined || node.empty()) {
    return
  }
  graph.nodes('.selected').removeClass('selected')
  node.addClass('selected')
  graph.stop(true)
  graph.animate({ center: { eles: node }, zoom: maximumFittingZoom }, focusAnimation)
}

defineExpose({ focusSubject })

function applyColorScheme() {
  graph?.style(buildGraphStyles())
}

function showOverview() {
  if (graph === undefined) {
    return
  }
  graph.elements().remove()
  graph.add(buildGraphElements(props.overview, props.marks))
  const layout = {
    name: 'fcose',
    animate: false,
    nodeDimensionsIncludeLabels: true,
    idealEdgeLength: 100,
    nodeSeparation: 120,
  } satisfies FcoseLayoutOptions
  graph.layout(layout as LayoutOptions).run()
  fitGraph()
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
</script>

<template>
  <div
    ref="container"
    class="h-full w-full"
    role="img"
    :aria-label="translate('Graph of your subjects')"
  ></div>
</template>
