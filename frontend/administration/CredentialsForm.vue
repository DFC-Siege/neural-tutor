<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../src/localization/translate'
import type { ActionOutcome } from '../src/server/server_action'
import type { Credentials } from '../src/accounts/account'

const props = defineProps<{
  submitLabel: string
  passwordAutocomplete: 'current-password' | 'new-password'
  cancel?: () => void
  submit: (credentials: Credentials) => Promise<ActionOutcome>
}>()

const email = ref('')
const password = ref('')

async function submitCredentials() {
  const outcome = await props.submit({ email: email.value, password: password.value })
  if (outcome === 'succeeded') {
    email.value = ''
    password.value = ''
  }
}
</script>

<template>
  <form class="grid max-w-form gap-3" @submit.prevent="submitCredentials">
    <label class="field-label">
      {{ translate('Email') }}
      <input v-model="email" type="email" class="text-field" autocomplete="off" required />
    </label>
    <label class="field-label">
      {{ translate('Password') }}
      <input
        v-model="password"
        type="password"
        class="text-field"
        minlength="12"
        :autocomplete="passwordAutocomplete"
        required
      />
    </label>
    <div class="flex gap-2">
      <button type="submit" class="primary-button">{{ submitLabel }}</button>
      <button v-if="cancel" type="button" class="button" @click="cancel">
        {{ translate('Cancel') }}
      </button>
    </div>
  </form>
</template>
