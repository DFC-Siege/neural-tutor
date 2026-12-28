<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { matchSuggestions } from '../learning/subject_suggestion'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'

const { state, runAction, cancelAction } = useServerAction()
const matchedCount = ref<number>()

onBeforeUnmount(cancelAction)

function match() {
  matchedCount.value = undefined
  return runAction(async (cancellation) => {
    matchedCount.value = await matchSuggestions(cancellation)
  })
}
</script>

<template>
  <div class="grid justify-items-start gap-3">
    <p class="text-muted">
      {{
        translate(
          'Your model compares the suggested subjects with your chapters and lessons, and links the ones you learn there already. New lessons do this by themselves.',
        )
      }}
    </p>
    <button type="button" class="button" :disabled="state.status === 'running'" @click="match">
      {{ translate('Link suggestions to my lessons') }}
    </button>
    <ActionFeedback
      :state="state"
      :running-message="translate('Comparing with your lessons…')"
      :cancel="cancelAction"
    />
    <p v-if="matchedCount !== undefined" role="status">
      {{ translate('Linked suggestions: {count}', { count: matchedCount }) }}
    </p>
  </div>
</template>
