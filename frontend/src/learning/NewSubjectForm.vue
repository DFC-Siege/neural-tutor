<script setup lang="ts">
import { ref, useTemplateRef } from 'vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import { useServerAction } from '../server/server_action'
import { introduceSubject } from './subject'

const emit = defineEmits<{ introduced: [subjectId: string] }>()

const { state, runAction } = useServerAction()
const title = ref('')
const input = useTemplateRef('input')

useKeyboardShortcuts({ '/': () => input.value?.focus() })

function submit() {
  return runAction(async () => {
    const { subject_id } = await introduceSubject(title.value)
    title.value = ''
    input.value?.blur()
    emit('introduced', subject_id)
  })
}
</script>

<template>
  <form class="new-subject-form" @submit.prevent="submit">
    <input
      ref="input"
      v-model="title"
      aria-label="New subject"
      placeholder="What do you want to learn? (/)"
      maxlength="200"
      required
      @keydown.esc="input?.blur()"
    />
    <button type="submit" :disabled="state.status === 'running'">Learn</button>
    <ActionFeedback :state="state" running-message="Preparing your first lesson…" />
  </form>
</template>

<style scoped>
.new-subject-form {
  display: flex;
  flex: 1;
  flex-wrap: wrap;
  gap: 0.5rem;
}

input {
  flex: 1;
  min-width: 8rem;
  max-width: 28rem;
}

.feedback {
  align-self: center;
}
</style>
