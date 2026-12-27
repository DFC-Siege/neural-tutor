<script setup lang="ts">
import { computed, ref } from 'vue'
import type { OwnTool } from './custom_tool'
import type { ProgressPlace } from './progress/saved_progress'
import ToolActions from './ToolActions.vue'
import ToolPreview from './ToolPreview.vue'
import ToolProgress from './progress/ToolProgress.vue'
import ToolStatusMessage from './ToolStatusMessage.vue'

const props = defineProps<{ ownTool: OwnTool; reloadTools: () => Promise<void> }>()

const tool = computed(() => props.ownTool.tool)
const progressPlace = computed<ProgressPlace>(() => `/custom-tools/${props.ownTool.id}`)
const restartCount = ref(0)
</script>

<template>
  <section class="my-4 grid min-w-0 grid-cols-1 gap-3 rounded-control border border-border p-4">
    <ToolStatusMessage v-if="tool.status !== 'usable'" :status="tool.status" />
    <ToolPreview
      v-else
      :key="`${tool.version}:${restartCount}`"
      :preview-id="`${ownTool.id}:${tool.version}`"
      :tool="tool"
      :progress-place="progressPlace"
    />
    <ToolProgress :place="progressPlace" @restart="restartCount += 1" />
    <ToolActions
      :tool-id="ownTool.id"
      :tool="tool"
      :can-be-restored="ownTool.can_be_restored"
      :reload-tools="reloadTools"
    />
  </section>
</template>
