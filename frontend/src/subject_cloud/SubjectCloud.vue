<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef, watch } from 'vue'
import { appearance } from '../appearance/appearance'
import type { KnowledgeOverview } from '../knowledge_graph/knowledge_overview'
import { translate } from '../localization/translate'
import CloudLegend from './CloudLegend.vue'
import { createCloudView, type CloudView } from './cloud_view'
import { useFullScreen } from './full_screen'
import FullScreenButton from './FullScreenButton.vue'
import type { CloudSelection } from './interaction/cloud_selection'
import { buildSubjectMap, type CloudSubject, type CloudTopic } from './map/subject_map'
import CloudSettingsButton from './settings/CloudSettingsButton.vue'
import CloudSettingsPanel from './settings/CloudSettingsPanel.vue'
import { cloudSettings } from './settings/cloud_settings'
import SubjectCard from './SubjectCard.vue'

const props = defineProps<{
  overview: KnowledgeOverview
  favoriteSubjectIds: ReadonlySet<string>
  searchText: string
}>()
const emit = defineEmits<{ openSubject: [subjectId: string] }>()

const zoomStep = 1.4

const container = useTemplateRef('container')
const canvas = useTemplateRef('canvas')
const { isFullScreen, toggleFullScreen } = useFullScreen(container)
const selection = shallowRef<CloudSelection>({ kind: 'nothing' })
const areSettingsShown = ref(false)
const colorScheme = window.matchMedia('(prefers-color-scheme: dark)')
const resizeObserver = new ResizeObserver(([entry]) => {
  if (entry !== undefined) {
    view?.resize(entry.contentRect.width, entry.contentRect.height)
  }
})
let view: CloudView | undefined

onMounted(() => {
  if (canvas.value === null || container.value === null) {
    return
  }
  view = createCloudView(canvas.value, buildMap(), cloudSettings.value, {
    select(changedSelection) {
      selection.value = changedSelection
      areSettingsShown.value = areSettingsShown.value && changedSelection.kind !== 'subject'
    },
    openSubject: (subject) => emit('openSubject', subject.id),
  })
  view.showFavorites(props.favoriteSubjectIds)
  view.search(props.searchText)
  resizeObserver.observe(container.value)
  colorScheme.addEventListener('change', refreshColors)
  window.addEventListener('keydown', clearOnEscape)
})

onBeforeUnmount(() => {
  resizeObserver.disconnect()
  colorScheme.removeEventListener('change', refreshColors)
  window.removeEventListener('keydown', clearOnEscape)
  view?.release()
})

watch(
  () => props.overview,
  () => view?.showMap(buildMap()),
)
watch(
  () => props.favoriteSubjectIds,
  (subjectIds) => view?.showFavorites(subjectIds),
)
watch(
  () => props.searchText,
  (searchText) => view?.search(searchText),
)
watch(cloudSettings, (settings) => view?.changeSettings(settings))
watch(appearance, () => nextTick(refreshColors), { deep: true })

function buildMap() {
  return buildSubjectMap(props.overview, translate('Uncategorized'))
}

function refreshColors() {
  view?.refreshColors()
}

function clearOnEscape(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    view?.clearSelection()
  }
}

function selectTopic(topic: CloudTopic) {
  view?.select({ kind: 'topic', topic })
}

function selectSubject(subject: CloudSubject) {
  view?.select({ kind: 'subject', subject })
}

defineExpose({ hoverSubject: (subjectId: string | null) => view?.hoverSubject(subjectId) })
</script>

<template>
  <div
    ref="container"
    class="overflow-hidden bg-background"
    :class="isFullScreen ? 'fixed inset-0 z-30' : 'relative h-full w-full'"
  >
    <canvas
      ref="canvas"
      class="absolute inset-0 h-full w-full cursor-grab touch-none"
      role="img"
      :aria-label="translate('Cloud of your subjects')"
    ></canvas>
    <SubjectCard
      v-if="selection.kind === 'subject' && !areSettingsShown"
      :subject="selection.subject"
      :topic-colors="(topic) => view?.describeTopicColor(topic) ?? ''"
      @select-topic="selectTopic"
      @select-subject="selectSubject"
      @close="view?.clearSelection()"
    />
    <CloudSettingsPanel v-if="areSettingsShown" />
    <CloudLegend />
    <div class="absolute top-3 right-3 flex gap-2">
      <CloudSettingsButton
        :are-settings-shown="areSettingsShown"
        @toggle="areSettingsShown = !areSettingsShown"
      />
      <FullScreenButton :is-full-screen="isFullScreen" @toggle="toggleFullScreen" />
    </div>
    <div class="absolute right-3 bottom-3 flex gap-2 text-sm">
      <button
        type="button"
        class="button"
        :aria-label="translate('Zoom out')"
        @click="view?.zoomBy(1 / zoomStep)"
      >
        −
      </button>
      <button type="button" class="button" @click="view?.showAll()">
        {{ translate('Show all') }}
      </button>
      <button
        type="button"
        class="button"
        :aria-label="translate('Zoom in')"
        @click="view?.zoomBy(zoomStep)"
      >
        +
      </button>
    </div>
  </div>
</template>
