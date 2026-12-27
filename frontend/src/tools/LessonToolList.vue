<script setup lang="ts">
import { translate } from '../localization/translate'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import InteractiveTool from './InteractiveTool.vue'
import { toolNames, type LessonTool } from './lesson_tool'

defineProps<{ tools: LessonTool[] }>()
</script>

<template>
  <section
    v-for="(tool, index) in tools"
    :key="index"
    class="my-4 grid gap-3 rounded-control border border-border p-4"
    :aria-label="translate(toolNames[tool.kind])"
  >
    <p>
      <strong>{{ translate('Try it:') }}</strong> <InlineMarkdown :text="tool.task" />
    </p>
    <InteractiveTool :settings="tool" />
  </section>
</template>
