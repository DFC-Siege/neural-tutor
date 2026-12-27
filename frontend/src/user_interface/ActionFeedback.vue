<script setup lang="ts">
import { translate } from '../localization/translate'
import type { ActionState } from '../server/server_action'

defineProps<{ state: ActionState; runningMessage: string; cancel?: () => void }>()
</script>

<template>
  <div v-if="state.status === 'running'" class="flex items-center gap-3 text-muted" role="status">
    <span class="size-2 animate-pulse rounded-full bg-accent" aria-hidden="true"></span>
    {{ runningMessage }}
    <button v-if="cancel" type="button" class="button" @click="cancel">
      {{ translate('Cancel') }}
    </button>
  </div>
  <p v-else-if="state.status === 'failed'" class="wrap-anywhere text-error" role="alert">
    {{ state.message }}
  </p>
</template>
