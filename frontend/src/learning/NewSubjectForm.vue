<script setup lang="ts">
import { onBeforeUnmount, ref, useId, useTemplateRef } from 'vue'
import { translate, type TranslationKey } from '../localization/translate'
import LanguageModelPicker from '../language_models/LanguageModelPicker.vue'
import type { QuestionAttachment } from '../media/attachments/attachment'
import AttachmentField from '../media/attachments/AttachmentField.vue'
import { searchVideosForNewLesson } from '../media/video_search'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import { planSubject } from './plan/learning_plan'
import WishField from './plan/WishField.vue'
import { introduceSubject } from './subject'

const emit = defineEmits<{ introduced: [subjectId: string] }>()

const { state, runAction, cancelAction } = useServerAction()
type LearningStart = 'explanation' | 'plan'

const startLabels: Record<LearningStart, TranslationKey> = {
  explanation: 'Just explain it',
  plan: 'Make a plan',
}
const runningMessages: Record<LearningStart, TranslationKey> = {
  explanation: 'Preparing your first lesson…',
  plan: 'Looking at how this is best taught…',
}

const title = ref('')
const wish = ref('')
const selectedStart = ref<LearningStart>('explanation')
const attachments = ref<QuestionAttachment[]>([])
const isReadingFiles = ref(false)
const inputId = useId()
const input = useTemplateRef('input')

useKeyboardShortcuts({ '/': () => input.value?.focus() })
onBeforeUnmount(cancelAction)

async function submit() {
  if (isReadingFiles.value) {
    return
  }
  await runAction(async (cancellation) => {
    if (selectedStart.value === 'plan') {
      const { subject_id } = await planSubject(title.value, wish.value, cancellation)
      emit('introduced', subject_id)
      return
    }
    const { subject_id, new_lesson } = await introduceSubject(
      title.value,
      'open_known_lessons',
      attachments.value,
      cancellation,
    )
    if (new_lesson?.video_would_help) {
      searchVideosForNewLesson(new_lesson.inquiry_id)
    }
    emit('introduced', subject_id)
  })
}
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit">
    <label class="section-title" :for="inputId">
      {{ translate('What do you want to learn?') }}
    </label>
    <AttachmentField
      v-model="attachments"
      v-model:is-reading="isReadingFiles"
      :is-disabled="state.status === 'running'"
      :accepts-files="selectedStart === 'explanation'"
    >
      <input
        :id="inputId"
        ref="input"
        v-model="title"
        class="attachment-field-input"
        :placeholder="translate('A subject, or a question')"
        :title="translate('Press / to jump here')"
        maxlength="200"
        required
        :disabled="state.status === 'running'"
        @keydown.esc="input?.blur()"
      />
    </AttachmentField>
    <fieldset class="flex flex-wrap gap-4" :disabled="state.status === 'running'">
      <legend class="sr-only">{{ translate('How to start') }}</legend>
      <label v-for="(label, start) in startLabels" :key="start" class="flex items-center gap-2">
        <input v-model="selectedStart" type="radio" :value="start" class="accent-accent" />
        {{ translate(label) }}
      </label>
    </fieldset>
    <fieldset v-if="selectedStart === 'plan'" class="grid" :disabled="state.status === 'running'">
      <WishField v-model="wish" />
    </fieldset>
    <LanguageModelPicker :is-disabled="state.status === 'running'" />
    <button
      v-if="state.status !== 'running'"
      type="submit"
      class="primary-button"
      :disabled="isReadingFiles"
    >
      {{ translate('Learn') }}
    </button>
    <ActionFeedback
      :state="state"
      :running-message="translate(runningMessages[selectedStart])"
      :cancel="cancelAction"
    />
  </form>
</template>
