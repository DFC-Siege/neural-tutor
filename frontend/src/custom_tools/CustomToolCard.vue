<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { reportCrash, type CustomToolUse } from './custom_tool'
import CustomToolFrame from './CustomToolFrame.vue'
import ToolActions from './ToolActions.vue'
import ToolStatusMessage from './ToolStatusMessage.vue'

const props = defineProps<{ toolUse: CustomToolUse; reloadTools: () => Promise<void> }>()

const tool = computed(() => props.toolUse.tool)
const { state, runAction } = useServerAction()

function handleCrash(version: number, message: string) {
  return runAction(async () => {
    await reportCrash(props.toolUse.id, version, message)
    await props.reloadTools()
  })
}
</script>

<template>
  <section
    :id="toolUse.id"
    class="my-4 grid gap-3 rounded-control border border-border p-4"
    :aria-label="translate('Tool made for this lesson')"
  >
    <ToolStatusMessage v-if="tool.status !== 'usable'" :status="tool.status" />
    <template v-else>
      <p>
        <strong>{{ translate('Try it:') }}</strong> <InlineMarkdown :text="toolUse.task" />
      </p>
      <CustomToolFrame
        :key="tool.version"
        :start-id="`${toolUse.id}:${tool.version}`"
        :tool="tool"
        @crash="handleCrash(tool.version, $event)"
      />
      <small class="text-muted">
        {{ tool.name }} · {{ translate('Made by a language model, so it can contain mistakes.') }}
      </small>
    </template>
    <ToolActions
      :tool-id="toolUse.tool_id"
      :tool="tool"
      :can-be-restored="toolUse.can_be_restored"
      :reload-tools="reloadTools"
    />
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </section>
</template>
