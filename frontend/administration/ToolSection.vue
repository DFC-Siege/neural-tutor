<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { translate } from '../src/localization/translate'
import type { SharedTool } from '../src/custom_tools/custom_tool'
import SharedToolItem from '../src/custom_tools/SharedToolItem.vue'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import {
  deleteSharedTool,
  loadManagedTools,
  reviewTool,
  type ManagedTools,
  type ReviewDecision,
  type WaitingTool,
} from './tool_review'
import WaitingToolItem from './WaitingToolItem.vue'

const { state, runAction } = useServerAction()
const tools = ref<ManagedTools>({ waiting_tools: [], shared_tools: [] })

onMounted(() => runAction(reloadTools))

async function reloadTools() {
  tools.value = await loadManagedTools()
}

function findOriginal({ original_id }: WaitingTool) {
  return tools.value.shared_tools.find(({ id }) => id === original_id)
}

function review(tool: WaitingTool, decision: ReviewDecision) {
  return runAction(async () => {
    await reviewTool(tool, decision)
    await reloadTools()
  })
}

function confirmDeletion({ id, name }: SharedTool) {
  if (
    window.confirm(
      translate('Stop sharing {name}? Learners who already have it keep their copy.', { name }),
    )
  ) {
    return runAction(async () => {
      await deleteSharedTool(id)
      await reloadTools()
    })
  }
}
</script>

<template>
  <section class="grid min-w-0 grid-cols-1 gap-4">
    <h2 class="section-title">{{ translate('Tools') }}</h2>
    <p class="text-muted">
      {{
        translate(
          'Learners offered these to share with everyone. Try a tool and check that it is right and holds nothing personal before you share it.',
        )
      }}
    </p>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <h3 class="font-semibold">{{ translate('Waiting for review') }}</h3>
    <ul v-if="tools.waiting_tools.length > 0" class="grid grid-cols-1 gap-3">
      <WaitingToolItem
        v-for="tool in tools.waiting_tools"
        :key="`${tool.id}:${tool.version}`"
        :tool="tool"
        :original="findOriginal(tool)"
        @review="review(tool, $event)"
      />
    </ul>
    <p v-else class="text-muted">{{ translate('Nothing to review.') }}</p>
    <h3 class="font-semibold">{{ translate('Shared with everyone') }}</h3>
    <ul v-if="tools.shared_tools.length > 0" class="grid grid-cols-1 gap-3">
      <SharedToolItem v-for="tool in tools.shared_tools" :key="tool.id" :tool="tool">
        <button
          type="button"
          class="icon-button justify-self-start text-sm"
          @click="confirmDeletion(tool)"
        >
          {{ translate('Stop sharing') }}
        </button>
      </SharedToolItem>
    </ul>
    <p v-else class="text-muted">{{ translate('No shared tools yet.') }}</p>
  </section>
</template>
