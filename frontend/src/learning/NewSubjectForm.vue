<script setup lang="ts">
import { onBeforeUnmount, ref, useTemplateRef } from 'vue'
import LanguageModelPicker from '../language_models/LanguageModelPicker.vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import { introduceSubject } from './subject'

const emit = defineEmits<{ introduced: [subjectId: string] }>()

const { state, runAction, cancelAction } = useServerAction()
const title = ref('')
const input = useTemplateRef('input')

useKeyboardShortcuts({ '/': () => input.value?.focus() })
onBeforeUnmount(cancelAction)

function submit() {
  return runAction(async (cancellation) => {
    const { subject_id } = await introduceSubject(title.value, cancellation)
    emit('introduced', subject_id)
  })
}
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit">
    <label class="field-label">
      <span class="section-title">What do you want to learn?</span>
      <input
        ref="input"
        v-model="title"
        class="text-field"
        placeholder="A subject, or a question"
        title="Press / to jump here"
        maxlength="200"
        required
        :disabled="state.status === 'running'"
        @keydown.esc="input?.blur()"
      />
    </label>
    <LanguageModelPicker :is-disabled="state.status === 'running'" />
    <button v-if="state.status !== 'running'" type="submit" class="primary-button">Learn</button>
    <ActionFeedback
      :state="state"
      running-message="Preparing your first lesson…"
      :cancel="cancelAction"
    />
  </form>
</template>
