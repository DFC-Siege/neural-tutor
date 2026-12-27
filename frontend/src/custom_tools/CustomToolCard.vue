<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { reportCrash, type CustomToolUse } from './custom_tool'
import CustomToolFrame from './CustomToolFrame.vue'
import type { ProgressPlace } from './progress/saved_progress'
import ToolActions from './ToolActions.vue'
import ToolProgress from './progress/ToolProgress.vue'
import ToolStatusMessage from './ToolStatusMessage.vue'

const props = defineProps<{ toolUse: CustomToolUse; reloadTools: () => Promise<void> }>()

const tool = computed(() => props.toolUse.tool)
const progressPlace = computed<ProgressPlace>(() => `/custom-tool-uses/${props.toolUse.id}`)
const restartCount = ref(0)
const { state, runAction } = useServerAction()

function handleCrash(version: number, message: string) {
  return runAction(async () => {
    await reportCrash(props.toolUse.id, version, message)
    await props.reloadTools()
  })
}

function restart() {
  restartCount.value += 1
  return runAction(props.reloadTools)
}
</script>

<template>
  <section
    :id="toolUse.id"
    class="my-4 grid min-w-0 grid-cols-1 gap-3 rounded-control border border-border p-4"
    :aria-label="translate('Tool made for this lesson')"
  >
    <ToolStatusMessage v-if="tool.status !== 'usable'" :status="tool.status" />
    <template v-else>
      <p>
        <strong>{{ translate('Try it:') }}</strong> <InlineMarkdown :text="toolUse.task" />
      </p>
      <CustomToolFrame
        :key="`${tool.version}:${restartCount}`"
        :start-id="`${toolUse.id}:${tool.version}`"
        :tool="tool"
        :progress-place="progressPlace"
        @crash="handleCrash(tool.version, $event)"
      />
    </template>
    <ToolProgress :place="progressPlace" @restart="restart" />
    <small v-if="tool.status === 'usable'" class="text-muted">
      <RouterLink class="text-link" :to="{ name: 'tool', params: { toolId: toolUse.tool_id } }">{{
        tool.name
      }}</RouterLink>
      · {{ translate('Made by a language model, so it can contain mistakes.') }}
    </small>
    <ToolActions
      :tool-id="toolUse.tool_id"
      :tool="tool"
      :can-be-restored="toolUse.can_be_restored"
      :reload-tools="reloadTools"
    />
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </section>
</template>
