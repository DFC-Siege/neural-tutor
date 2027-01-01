<script setup lang="ts">
import { ref } from 'vue'
import { translate, type TranslationKey } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { checkLesson, type ReviewOutcome } from './lesson_correction'

const props = defineProps<{ inquiryId: string }>()

const outcomeDescriptions: Record<ReviewOutcome, TranslationKey> = {
  no_mistakes: 'No mistakes found',
  corrected: 'Mistakes were found and corrected',
  failed: 'The lesson could not be checked. Try again',
}

const { state, runAction } = useServerAction()
const outcome = ref<ReviewOutcome>()

function check() {
  return runAction(async () => {
    outcome.value = undefined
    outcome.value = await checkLesson(props.inquiryId)
  })
}
</script>

<template>
  <div class="my-4 flex flex-wrap items-center gap-3">
    <button
      v-if="state.status !== 'running'"
      type="button"
      class="button"
      :title="translate('Look for mistakes in the text, cards and exercises')"
      @click="check"
    >
      {{ translate('Check this lesson') }}
    </button>
    <ActionFeedback :state="state" :running-message="translate('Checking this lesson…')" />
    <span v-if="outcome && state.status === 'idle'" class="text-muted" role="status">
      {{ translate(outcomeDescriptions[outcome]) }}
    </span>
  </div>
</template>
