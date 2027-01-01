<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { lessonCorrections, undoCorrection } from './lesson_correction'

const props = defineProps<{ inquiryId: string }>()

const { state, runAction } = useServerAction()
const correction = computed(() =>
  lessonCorrections.value.find(({ inquiry_id }) => inquiry_id === props.inquiryId),
)
</script>

<template>
  <details v-if="correction" class="my-4 rounded-control border border-border p-4">
    <summary class="cursor-pointer text-muted">
      {{
        translate('This lesson was corrected ({count})', {
          count: correction.corrected_mistakes.length,
        })
      }}
    </summary>
    <ul class="my-4 grid gap-4">
      <li
        v-for="({ quote, replacement, reason }, position) in correction.corrected_mistakes"
        :key="position"
        class="grid gap-1 wrap-anywhere"
      >
        <del class="text-muted"><InlineMarkdown :text="quote" /></del>
        <ins class="no-underline"><InlineMarkdown :text="replacement" /></ins>
        <small class="text-muted"><InlineMarkdown :text="reason" /></small>
      </li>
    </ul>
    <button
      type="button"
      class="button"
      :disabled="state.status === 'running'"
      @click="runAction(() => undoCorrection(inquiryId))"
    >
      {{ translate('Put the old text back') }}
    </button>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </details>
</template>
