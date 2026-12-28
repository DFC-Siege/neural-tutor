<script setup lang="ts">
import { translate } from '../localization/translate'

defineProps<{ isFullScreen: boolean }>()
defineEmits<{ toggle: [] }>()
</script>

<template>
  <button
    type="button"
    class="button grid place-items-center"
    :aria-label="isFullScreen ? translate('Leave full screen') : translate('Full screen')"
    :title="isFullScreen ? translate('Leave full screen') : translate('Full screen')"
    @click="$emit('toggle')"
  >
    <svg
      class="size-4"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path v-if="isFullScreen" d="M9 3v6H3M15 3v6h6M9 21v-6H3M15 21v-6h6" />
      <path v-else d="M3 9V3h6M21 9V3h-6M3 15v6h6M21 15v6h-6" />
    </svg>
  </button>
</template>
