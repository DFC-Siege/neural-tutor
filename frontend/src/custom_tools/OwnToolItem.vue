<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import type { OwnTool } from './custom_tool'
import FailedChange from './FailedChange.vue'
import ToolActions from './ToolActions.vue'
import ToolStatusMessage from './ToolStatusMessage.vue'

const props = defineProps<{ ownTool: OwnTool; reloadTools: () => Promise<void> }>()

const tool = computed(() => props.ownTool.tool)
const lessonDescription = computed(() => {
  const count = props.ownTool.lesson_count
  return count === 1
    ? translate('Used in 1 lesson')
    : translate('Used in {count} lessons', { count })
})
</script>

<template>
  <li class="tool-item">
    <RouterLink
      class="text-link justify-self-start font-semibold wrap-anywhere"
      :to="{ name: 'tool', params: { toolId: ownTool.id } }"
    >
      <span :class="{ 'line-clamp-2': tool.status !== 'usable' }">
        {{ tool.status === 'usable' ? tool.name : ownTool.purpose }}
      </span>
    </RouterLink>
    <ToolStatusMessage v-if="tool.status !== 'usable'" :status="tool.status" />
    <small class="text-muted">
      {{ lessonDescription }}
      <template v-if="ownTool.is_shared">{{ translate('· Shared with everyone') }}</template>
    </small>
    <FailedChange :own-tool="ownTool" />
    <ToolActions
      class="mt-auto"
      :tool-id="ownTool.id"
      :tool="tool"
      :can-be-restored="ownTool.can_be_restored"
      :reload-tools="reloadTools"
    />
  </li>
</template>
