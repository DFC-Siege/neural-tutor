<script setup lang="ts">
import { onBeforeUnmount, ref, useTemplateRef } from 'vue'
import { translate, type TranslationKey } from '../localization/translate'
import LanguageModelPicker from '../language_models/LanguageModelPicker.vue'
import type { QuestionImage } from '../media/question_images'
import QuestionImagePicker from '../media/QuestionImagePicker.vue'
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
const images = ref<QuestionImage[]>([])
const input = useTemplateRef('input')
const imagePicker = useTemplateRef('imagePicker')

useKeyboardShortcuts({ '/': () => input.value?.focus() })
onBeforeUnmount(cancelAction)

function submit() {
  return runAction(async (cancellation) => {
    if (selectedStart.value === 'plan') {
      const { subject_id } = await planSubject(title.value, wish.value, cancellation)
      emit('introduced', subject_id)
      return
    }
    const { subject_id, new_inquiry_id } = await introduceSubject(
      title.value,
      images.value,
      cancellation,
    )
    if (new_inquiry_id !== null) {
      searchVideosForNewLesson(new_inquiry_id)
    }
    emit('introduced', subject_id)
  })
}
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit">
    <label class="field-label">
      <span class="section-title">{{ translate('What do you want to learn?') }}</span>
      <input
        ref="input"
        v-model="title"
        class="text-field"
        :placeholder="translate('A subject, or a question')"
        :title="translate('Press / to jump here')"
        maxlength="200"
        required
        :disabled="state.status === 'running'"
        @paste="imagePicker?.addPastedFiles($event)"
        @keydown.esc="input?.blur()"
      />
    </label>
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
    <QuestionImagePicker
      v-else
      ref="imagePicker"
      v-model="images"
      :is-disabled="state.status === 'running'"
    />
    <LanguageModelPicker :is-disabled="state.status === 'running'" />
    <button v-if="state.status !== 'running'" type="submit" class="primary-button">
      {{ translate('Learn') }}
    </button>
    <ActionFeedback
      :state="state"
      :running-message="translate(runningMessages[selectedStart])"
      :cancel="cancelAction"
    />
  </form>
</template>
