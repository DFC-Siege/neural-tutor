<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../localization/translate'
import type { OwnTool } from './custom_tool'
import ToolActions from './ToolActions.vue'
import ToolPreview from './ToolPreview.vue'
import ToolStatusMessage from './ToolStatusMessage.vue'

const props = defineProps<{ ownTool: OwnTool; reloadTools: () => Promise<void> }>()

const isOpen = ref(false)
const tool = computed(() => props.ownTool.tool)
const lessonDescription = computed(() => {
  const count = props.ownTool.lesson_count
  return count === 1
    ? translate('Used in 1 lesson')
    : translate('Used in {count} lessons', { count })
})
</script>

<template>
  <li class="grid min-w-0 grid-cols-1 gap-3 rounded-control border border-border bg-surface p-4">
    <button
      v-if="tool.status === 'usable'"
      type="button"
      class="cursor-pointer text-left font-semibold wrap-anywhere"
      :aria-expanded="isOpen"
      @click="isOpen = !isOpen"
    >
      <span aria-hidden="true" class="mr-2 text-sm text-muted">{{ isOpen ? '▾' : '▸' }}</span>
      {{ tool.name }}
    </button>
    <template v-else>
      <p class="line-clamp-2 wrap-anywhere">{{ ownTool.purpose }}</p>
      <ToolStatusMessage :status="tool.status" />
    </template>
    <small class="text-muted">
      {{ lessonDescription
      }}<template v-if="ownTool.is_shared"> {{ translate('· Shared with everyone') }}</template>
    </small>
    <p v-if="ownTool.failed_change" class="text-sm text-error">
      {{
        translate('This change did not work, so the tool stayed the same: {change}', {
          change: ownTool.failed_change,
        })
      }}
    </p>
    <ToolPreview
      v-if="isOpen && tool.status === 'usable'"
      :key="tool.version"
      :preview-id="`${ownTool.id}:${tool.version}`"
      :tool="tool"
    />
    <ToolActions
      :tool-id="ownTool.id"
      :tool="tool"
      :can-be-restored="ownTool.can_be_restored"
      :reload-tools="reloadTools"
    />
  </li>
</template>
