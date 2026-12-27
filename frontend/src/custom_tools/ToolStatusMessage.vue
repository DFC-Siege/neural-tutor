<script setup lang="ts">
import { translate, type TranslationKey } from '../localization/translate'
import type { UnusableToolStatus } from './custom_tool'

defineProps<{ status: UnusableToolStatus }>()

const descriptions: Record<Exclude<UnusableToolStatus, 'waiting_for_model'>, TranslationKey> = {
  paused: 'This tool waits until its model can be used again.',
  requested: 'This tool is being made. You can keep reading.',
  crashed: 'This tool stopped working and is being repaired.',
  changing: 'This tool is being changed.',
  broken: 'This tool was made, but it did not work.',
}
</script>

<template>
  <p class="text-sm text-muted" role="status">
    <template v-if="status === 'waiting_for_model'">
      {{ translate('This tool can be made when you choose a model for it in the') }}
      <RouterLink class="text-link" :to="{ name: 'settings' }">{{
        translate('settings')
      }}</RouterLink>.
    </template>
    <template v-else>{{ translate(descriptions[status]) }}</template>
  </p>
</template>
