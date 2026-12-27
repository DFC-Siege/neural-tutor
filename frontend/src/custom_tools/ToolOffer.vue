<script setup lang="ts">
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { offerTool, withdrawTool, type OwnTool } from './custom_tool'

const props = defineProps<{ ownTool: OwnTool; reloadTools: () => Promise<void> }>()

const { state, runAction } = useServerAction()

function changeWith(action: (toolId: string) => Promise<void>) {
  return runAction(async () => {
    await action(props.ownTool.id)
    await props.reloadTools()
  })
}

function confirmOffer() {
  const consequence = translate(
    'Offer this tool to everyone? An administrator can then read the tool itself, but not your lessons or your progress.',
  )
  if (window.confirm(consequence)) {
    return changeWith(offerTool)
  }
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-2 text-sm">
    <span v-if="ownTool.sharing === 'shared'" class="text-muted">
      {{ translate('Shared with everyone') }}
    </span>
    <template v-else-if="ownTool.sharing === 'offered'">
      <span class="text-muted">{{ translate('Waiting for an administrator to share it') }}</span>
      <button type="button" class="icon-button" @click="changeWith(withdrawTool)">
        {{ translate('Withdraw') }}
      </button>
    </template>
    <button
      v-else-if="ownTool.tool.status === 'usable'"
      type="button"
      class="icon-button"
      @click="confirmOffer"
    >
      {{ translate('Offer to everyone') }}
    </button>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </div>
</template>
