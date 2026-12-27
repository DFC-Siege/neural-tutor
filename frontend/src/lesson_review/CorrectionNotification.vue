<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from 'vue'
import { translate } from '../localization/translate'
import { describeQuestion } from '../learning/inquiries/inquiry'
import { locateLesson } from '../knowledge_graph/lesson_location'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import {
  lessonCorrections,
  markCorrectionsSeen,
  reloadLessonCorrections,
} from './lesson_correction'

const checkIntervalInMilliseconds = 30_000

const { state, runAction } = useServerAction()
const unseenCorrections = computed(() => lessonCorrections.value.filter(({ is_seen }) => !is_seen))
let checkTimer: number | undefined

onMounted(() => {
  check()
  checkTimer = window.setInterval(check, checkIntervalInMilliseconds)
  document.addEventListener('visibilitychange', check)
})

onBeforeUnmount(() => {
  window.clearInterval(checkTimer)
  document.removeEventListener('visibilitychange', check)
  lessonCorrections.value = []
})

async function check() {
  if (document.visibilityState === 'visible') {
    await reloadLessonCorrections().catch(() => undefined)
  }
}
</script>

<template>
  <aside
    v-if="unseenCorrections.length > 0"
    class="fixed inset-x-2 top-28 z-10 grid gap-2 rounded-control border border-border bg-surface p-4 shadow-lg sm:top-16 sm:left-auto sm:w-form"
    role="status"
  >
    <div class="flex items-center justify-between gap-4">
      <strong>
        {{
          unseenCorrections.length === 1
            ? translate('A mistake in a lesson was fixed')
            : translate('Mistakes in {count} lessons were fixed', {
                count: unseenCorrections.length,
              })
        }}
      </strong>
      <button
        type="button"
        class="icon-button"
        :aria-label="translate('Dismiss')"
        :title="translate('Dismiss')"
        @click="runAction(() => markCorrectionsSeen(unseenCorrections))"
      >
        ✕
      </button>
    </div>
    <ul class="grid max-h-40 gap-2 overflow-y-auto">
      <li v-for="correction in unseenCorrections" :key="correction.inquiry_id">
        <RouterLink
          class="text-link"
          :to="locateLesson(correction)"
          @click="runAction(() => markCorrectionsSeen([correction]))"
        >
          {{ correction.subject_title }}:
          <InlineMarkdown :text="describeQuestion(correction.question)" />
        </RouterLink>
      </li>
    </ul>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </aside>
</template>
