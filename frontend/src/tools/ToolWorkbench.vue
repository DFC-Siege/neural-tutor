<script setup lang="ts">
import { computed, ref } from 'vue'
import InteractiveTool from './InteractiveTool.vue'
import { exampleInputs, toolNames, type LessonTool, type LessonToolKind } from './lesson_tool'

const props = defineProps<{ lessonTools: LessonTool[] }>()

const toolKinds = Object.keys(toolNames) as LessonToolKind[]
const selectedKind = ref<LessonToolKind>(props.lessonTools[0]?.kind ?? 'function_plot')

const inputs = computed(
  () =>
    props.lessonTools.find(({ kind }) => kind === selectedKind.value)?.inputs ??
    exampleInputs[selectedKind.value],
)
</script>

<template>
  <div class="grid gap-5">
    <div class="flex flex-wrap gap-2">
      <button
        v-for="kind in toolKinds"
        :key="kind"
        type="button"
        class="button aria-pressed:border-accent aria-pressed:text-accent"
        :aria-pressed="kind === selectedKind"
        @click="selectedKind = kind"
      >
        {{ toolNames[kind] }}
      </button>
    </div>
    <KeepAlive>
      <InteractiveTool :key="selectedKind" :kind="selectedKind" :inputs="inputs" />
    </KeepAlive>
  </div>
</template>
