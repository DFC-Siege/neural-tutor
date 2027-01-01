<script setup lang="ts">
import { ref, useTemplateRef, watch } from 'vue'
import { translate } from '../../localization/translate'
import LanguageModelPicker from '../../language_models/LanguageModelPicker.vue'
import type { QuestionAttachment } from '../../media/attachments/attachment'
import AttachmentField from '../../media/attachments/AttachmentField.vue'
import type { ActionOutcome } from '../../server/server_action'
import ChevronIcon from '../../user_interface/ChevronIcon.vue'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import { WHY_QUESTION } from './inquiry'
import { setQuestionDrawer } from './question_drawer'

const props = defineProps<{
  answeredQuestion: string
  isDisabled: boolean
  askQuestion: (question: string, attachments?: QuestionAttachment[]) => Promise<ActionOutcome>
}>()

const question = ref('')
const attachments = ref<QuestionAttachment[]>([])
const isReadingFiles = ref(false)
const input = useTemplateRef('input')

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
  if (isReadingFiles.value) {
    return
  }
  if ((await props.askQuestion(question.value, attachments.value)) === 'succeeded') {
    question.value = ''
    attachments.value = []
  }
}

defineExpose({ focus: () => input.value?.focus() })
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit">
    <div class="flex min-w-0 items-center justify-between gap-2">
      <p class="truncate text-sm text-muted">
        {{ translate('Asking about:') }} <InlineMarkdown :text="answeredQuestion" />
      </p>
      <button
        type="button"
        class="icon-button -my-1 mr-1.5 shrink-0"
        :aria-label="translate('Your question')"
        aria-expanded="true"
        aria-controls="question-drawer"
        @click="setQuestionDrawer('closed')"
      >
        <ChevronIcon />
      </button>
    </div>
    <div class="flex min-w-0 flex-wrap items-end justify-between gap-2 sm:flex-nowrap">
      <button
        type="button"
        class="button whitespace-nowrap"
        :title="translate('Ask why about the selected answer. Shortcut: W')"
        :disabled="isDisabled"
        @click="askQuestion(translate(WHY_QUESTION))"
      >
        {{ translate('But why?') }}
      </button>
      <AttachmentField
        v-model="attachments"
        v-model:is-reading="isReadingFiles"
        class="order-first basis-full sm:order-none sm:flex-1 sm:basis-0"
        :is-disabled="isDisabled"
        accepts-files
      >
        <textarea
          ref="input"
          v-model="question"
          class="attachment-field-input max-h-[40dvh] resize-none placeholder-shown:truncate"
          rows="1"
          :aria-label="translate('Your question')"
          :placeholder="translate('Ask your own question')"
          :title="translate('Shortcut: Q. Shift+Enter starts a new line')"
          maxlength="2000"
          required
          :disabled="isDisabled"
          @keydown.esc="input?.blur()"
          @keydown.enter.exact="submitWithEnter"
        ></textarea>
      </AttachmentField>
      <button type="submit" class="primary-button" :disabled="isDisabled || isReadingFiles">
        {{ translate('Ask') }}
      </button>
    </div>
    <LanguageModelPicker :is-disabled="isDisabled" />
  </form>
</template>
