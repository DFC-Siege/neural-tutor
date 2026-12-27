<script setup lang="ts">
import { computed } from 'vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { reportCrash, type CustomToolUse, type ToolRevision } from './custom_tool'
import CustomToolFrame from './CustomToolFrame.vue'

const props = defineProps<{ toolUse: CustomToolUse; reloadTools: () => Promise<void> }>()

const tool = computed(() => props.toolUse.tool)
const { state, runAction } = useServerAction()

function handleCrash(revision: ToolRevision, message: string) {
  return runAction(async () => {
    await reportCrash(props.toolUse.id, revision, message)
    await props.reloadTools()
  })
}
</script>

<template>
  <section
    class="my-4 grid gap-3 rounded-control border border-border p-4"
    aria-label="Tool made for this lesson"
  >
    <p v-if="tool.status === 'waiting_for_model'" class="text-sm text-muted">
      A tool for this lesson can be made when you choose a model for it in the
      <RouterLink class="text-link" :to="{ name: 'settings' }">settings</RouterLink>.
    </p>
    <p v-else-if="tool.status === 'requested'" class="text-sm text-muted" role="status">
      A tool to try this out is being made. You can keep reading.
    </p>
    <p v-else-if="tool.status === 'crashed'" class="text-sm text-muted" role="status">
      The tool for this lesson stopped working and is being repaired.
    </p>
    <p v-else-if="tool.status === 'broken'" class="text-sm text-muted">
      A tool was made for this lesson, but it did not work.
    </p>
    <template v-else>
      <p><strong>Try it:</strong> <InlineMarkdown :text="toolUse.task" /></p>
      <CustomToolFrame
        :key="tool.revision"
        :use-id="toolUse.id"
        :tool="tool"
        @crash="handleCrash(tool.revision, $event)"
      />
      <small class="text-muted">
        {{ tool.name }} · New, not reviewed. Made by a language model, so it can contain mistakes.
      </small>
    </template>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </section>
</template>
