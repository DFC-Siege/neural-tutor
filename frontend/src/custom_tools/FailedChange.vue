<script setup lang="ts">
import { translate } from '../localization/translate'
import type { OwnTool } from './custom_tool'

defineProps<{ ownTool: OwnTool }>()
</script>

<template>
  <p v-if="ownTool.failed_change" class="text-sm text-error">
    {{
      translate('This change did not work, so the tool stayed the same: {change}', {
        change: ownTool.failed_change,
      })
    }}
  </p>
</template>
