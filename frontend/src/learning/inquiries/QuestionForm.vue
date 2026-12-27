<script setup lang="ts">
import { ref, useTemplateRef, watch } from 'vue'
import { translate } from '../../localization/translate'
import LanguageModelPicker from '../../language_models/LanguageModelPicker.vue'
import type { QuestionImage } from '../../media/question_images'
import QuestionImagePicker from '../../media/QuestionImagePicker.vue'
import type { ActionOutcome } from '../../server/server_action'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import { WHY_QUESTION } from './inquiry'

const props = defineProps<{
  answeredQuestion: string
  isDisabled: boolean
  askQuestion: (question: string, images?: QuestionImage[]) => Promise<ActionOutcome>
}>()

const question = ref('')
const images = ref<QuestionImage[]>([])
const input = useTemplateRef('input')
const imagePicker = useTemplateRef('imagePicker')

watch(question, fitHeightToText, { flush: 'post' })

function fitHeightToText() {
  if (input.value) {
    input.value.style.height = 'auto'
    const borderHeight = input.value.offsetHeight - input.value.clientHeight
    input.value.style.height = `${input.value.scrollHeight + borderHeight}px`
  }
}

function submitWithEnter(event: KeyboardEvent) {
  if (!event.isComposing) {
    event.preventDefault()
    input.value?.form?.requestSubmit()
  }
}

async function submit() {
  if ((await props.askQuestion(question.value, images.value)) === 'succeeded') {
    question.value = ''
    images.value = []
  }
}

defineExpose({ focus: () => input.value?.focus() })
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit">
    <p class="truncate text-sm text-muted">
      {{ translate('Asking about:') }} <InlineMarkdown :text="answeredQuestion" />
    </p>
    <div class="flex min-w-0 items-end gap-2">
      <button
        type="button"
        class="button whitespace-nowrap"
        :title="translate('Ask why about the selected answer. Shortcut: W')"
        :disabled="isDisabled"
        @click="askQuestion(translate(WHY_QUESTION))"
      >
        {{ translate('But why?') }}
      </button>
      <textarea
        ref="input"
        v-model="question"
        class="text-field max-h-[40dvh] flex-1 resize-none"
        rows="1"
        :aria-label="translate('Your question')"
        :placeholder="translate('Ask your own question')"
        :title="translate('Shortcut: Q. Shift+Enter starts a new line')"
        maxlength="2000"
        required
        :disabled="isDisabled"
        @paste="imagePicker?.addPastedFiles($event)"
        @keydown.esc="input?.blur()"
        @keydown.enter.exact="submitWithEnter"
      ></textarea>
      <button type="submit" class="primary-button" :disabled="isDisabled">
        {{ translate('Ask') }}
      </button>
    </div>
    <QuestionImagePicker ref="imagePicker" v-model="images" :is-disabled="isDisabled" />
    <LanguageModelPicker :is-disabled="isDisabled" />
  </form>
</template>
