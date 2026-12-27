<script setup lang="ts">
import { translate } from '../localization/translate'

defineProps<{ label: string; purpose: 'current-password' | 'new-password' }>()
const password = defineModel<string>({ required: true })
</script>

<template>
  <label class="field-label">
    {{ label }}
    <input
      v-model="password"
      class="text-field"
      type="password"
      :autocomplete="purpose"
      minlength="12"
      required
    />
    <small v-if="purpose === 'new-password'" class="text-muted">{{
      translate('At least 12 characters')
    }}</small>
  </label>
</template>
