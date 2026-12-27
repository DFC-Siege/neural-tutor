<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../localization/translate'
import InteractiveTool from './InteractiveTool.vue'
import { exampleSettings, toolNames, type LessonTool, type ToolKind } from './lesson_tool'

const props = defineProps<{ usefulKinds: ToolKind[]; lessonTools: LessonTool[] }>()

const selectedKind = ref<ToolKind>(
  props.lessonTools[0]?.kind ?? props.usefulKinds[0] ?? 'function_plot',
)

const settings = computed(
  () =>
    props.lessonTools.find(({ kind }) => kind === selectedKind.value) ??
    exampleSettings[selectedKind.value],
)
</script>

<template>
  <div class="grid gap-5">
    <div v-if="usefulKinds.length > 1" class="flex flex-wrap gap-2">
      <button
        v-for="kind in usefulKinds"
        :key="kind"
        type="button"
        class="button aria-pressed:border-accent aria-pressed:text-accent"
        :aria-pressed="kind === selectedKind"
        @click="selectedKind = kind"
      >
        {{ translate(toolNames[kind]) }}
      </button>
    </div>
    <KeepAlive>
      <InteractiveTool :key="JSON.stringify(settings)" :settings="settings" />
    </KeepAlive>
  </div>
</template>
