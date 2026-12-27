<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import type { Credentials } from './account'
import { replaceTemporaryPassword } from './password'
import PasswordField from './PasswordField.vue'

const props = defineProps<{ credentials: Credentials }>()
const emit = defineEmits<{ open: [recoveryCode: string | null] }>()

const { state, runAction } = useServerAction()
const newPassword = ref('')

function submit() {
  return runAction(async () => {
    emit('open', await replaceTemporaryPassword(props.credentials, newPassword.value))
  })
}
</script>

<template>
  <form class="grid gap-4" @submit.prevent="submit">
    <h2 class="section-title">{{ translate('Choose your own password') }}</h2>
    <p>
      {{
        translate(
          'An administrator may know your current password. Your lessons are locked with a new one that only you know.',
        )
      }}
    </p>
    <PasswordField
      v-model="newPassword"
      :label="translate('New password')"
      purpose="new-password"
    />
    <button type="submit" class="primary-button" :disabled="state.status === 'running'">
      {{ translate('Continue') }}
    </button>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </form>
</template>
