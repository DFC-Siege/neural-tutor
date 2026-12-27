<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../../src/localization/translate'
import type { SharedTool } from '../../src/custom_tools/custom_tool'
import SharedToolItem from '../../src/custom_tools/SharedToolItem.vue'
import { compareCode, type CodeLine } from './code_difference'
import type { ReviewDecision, WaitingTool } from './tool_review'

const props = defineProps<{ tool: WaitingTool; original: SharedTool | undefined }>()
defineEmits<{ review: [decision: ReviewDecision] }>()

const lineStyles: Record<CodeLine['change'], string> = {
  same: '',
  added: 'text-accent',
  removed: 'text-error line-through',
}
const lineMarks: Record<CodeLine['change'], string> = { same: ' ', added: '+', removed: '-' }

const codeLines = ref<CodeLine[]>([])

function showCode() {
  codeLines.value = compareCode(props.original?.code ?? props.tool.code, props.tool.code)
}
</script>

<template>
  <SharedToolItem :tool="tool" :preview-id="`${tool.id}:${tool.version}`">
    <p v-if="original" class="text-sm">
      {{ translate('Changed version of the shared tool “{name}”', { name: original.name }) }}
    </p>
    <details @toggle.once="showCode">
      <summary class="cursor-pointer text-sm">
        {{ original ? translate('Changes in the code') : translate('Code') }}
      </summary>
      <pre
        class="mt-2 max-h-(--size-graph) overflow-auto text-xs"
      ><code v-for="(line, index) in codeLines" :key="index" class="block" :class="lineStyles[line.change]">{{ lineMarks[line.change] }} {{ line.text }}</code></pre>
    </details>
    <div class="flex flex-wrap gap-2">
      <button
        v-if="original"
        type="button"
        class="primary-button"
        @click="$emit('review', 'replace_original')"
      >
        {{ translate('Replace the shared tool') }}
      </button>
      <button
        type="button"
        :class="original ? 'button' : 'primary-button'"
        @click="$emit('review', 'add_shared')"
      >
        {{ original ? translate('Share as a separate tool') : translate('Share with everyone') }}
      </button>
      <button type="button" class="button" @click="$emit('review', 'keep_private')">
        {{ translate('Do not share') }}
      </button>
    </div>
  </SharedToolItem>
</template>
