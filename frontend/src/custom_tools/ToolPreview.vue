<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../localization/translate'
import type { UsableTool } from './custom_tool'
import CustomToolFrame from './CustomToolFrame.vue'

defineProps<{ previewId: string; tool: Omit<UsableTool, 'status' | 'version'> }>()

const crashMessage = ref<string>()
</script>

<template>
  <p v-if="crashMessage !== undefined" class="text-sm text-error">
    {{ translate('This tool stopped working: {error}', { error: crashMessage }) }}
  </p>
  <CustomToolFrame
    v-else
    :start-id="`preview:${previewId}`"
    :tool="tool"
    @crash="crashMessage = $event"
  />
</template>
