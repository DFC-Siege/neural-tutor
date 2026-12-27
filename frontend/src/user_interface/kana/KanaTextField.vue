<script setup lang="ts">
import { ref, useTemplateRef } from 'vue'
import { translate, type TranslationKey } from '../../localization/translate'
import { finishWriting, writeInScript, type WritingScript } from './kana'

defineProps<{ element: 'input' | 'textarea' }>()
defineOptions({ inheritAttrs: false })
const text = defineModel<string>({ required: true })

const scripts: { script: WritingScript; label: string; name: TranslationKey }[] = [
  { script: 'latin', label: 'abc', name: 'Latin letters' },
  { script: 'hiragana', label: 'あ', name: 'Hiragana' },
  { script: 'katakana', label: 'ア', name: 'Katakana' },
]
const selectedScript = ref<WritingScript>('latin')
const field = useTemplateRef<HTMLInputElement | HTMLTextAreaElement>('field')

function selectScript(script: WritingScript) {
  finish()
  selectedScript.value = script
  field.value?.focus()
}

function write(event: Event) {
  const target = event.target as HTMLInputElement | HTMLTextAreaElement
  if (event instanceof InputEvent && event.isComposing) {
    return
  }
  const cursor = target.selectionStart ?? target.value.length
  const textBeforeCursor = writeInScript(target.value.slice(0, cursor), selectedScript.value)
  target.value = textBeforeCursor + target.value.slice(cursor)
  target.setSelectionRange(textBeforeCursor.length, textBeforeCursor.length)
  text.value = target.value
}

function finish() {
  text.value = finishWriting(text.value, selectedScript.value)
}
</script>

<template>
  <div class="grid gap-2">
    <div class="flex items-center gap-2">
      <button
        v-for="{ script, label, name } in scripts"
        :key="script"
        type="button"
        :class="script === selectedScript ? 'primary-button' : 'button'"
        :aria-label="translate(name)"
        :aria-pressed="script === selectedScript"
        :title="translate(name)"
        @click="selectScript(script)"
      >
        {{ label }}
      </button>
      <small v-if="selectedScript !== 'latin'" class="text-muted">
        {{ translate('Type the sounds in Latin letters, like “konnichiha”') }}
      </small>
    </div>
    <component
      :is="element"
      ref="field"
      v-bind="$attrs"
      :value="text"
      class="text-field"
      autocapitalize="off"
      @input="write"
      @compositionend="write"
      @keydown.enter="$event.isComposing || finish()"
      @blur="finish"
    />
  </div>
</template>
