<script setup lang="ts">
import { onMounted, ref, useTemplateRef } from 'vue'
import { translate } from '../../localization/translate'
import type { ActionOutcome } from '../../server/server_action'

const props = defineProps<{
  initialContent: string
  isDisabled: boolean
  save: (content: string) => Promise<ActionOutcome>
  cancel?: () => void
  hasFocus?: boolean
}>()

const content = ref(props.initialContent)
const textField = useTemplateRef('textField')

onMounted(() => {
  if (props.hasFocus) {
    textField.value?.focus()
  }
})

function confirmCancellation() {
  const isUnchanged = content.value === props.initialContent
  if (
    props.cancel &&
    (isUnchanged || window.confirm(translate('Leave without saving this note?')))
  ) {
    props.cancel()
  }
}

async function submit() {
  if ((await props.save(content.value)) === 'succeeded') {
    content.value = ''
  }
}
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit" @keydown.esc="confirmCancellation">
    <textarea
      ref="textField"
      v-model="content"
      class="text-field"
      rows="5"
      maxlength="20000"
      :placeholder="translate('Write a note. Markdown works.')"
      :aria-label="translate('Note')"
      required
      :disabled="isDisabled"
    ></textarea>
    <div class="flex gap-2">
      <button type="submit" class="primary-button" :disabled="isDisabled">
        {{ translate('Save note') }}
      </button>
      <button
        v-if="cancel"
        type="button"
        class="button"
        :disabled="isDisabled"
        @click="confirmCancellation"
      >
        {{ translate('Cancel') }}
      </button>
    </div>
  </form>
</template>
