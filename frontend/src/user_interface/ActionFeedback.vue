<script setup lang="ts">
import type { ActionState } from '../server/server_action'

defineProps<{ state: ActionState; runningMessage: string }>()
</script>

<template>
  <p v-if="state.status === 'running'" class="feedback" role="status">{{ runningMessage }}</p>
  <p v-else-if="state.status === 'failed'" class="feedback failed" role="alert">
    {{ state.message }}
  </p>
</template>
