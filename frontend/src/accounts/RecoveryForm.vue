<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import type { Credentials } from './account'
import { recoverAccount, startOver } from './password'
import PasswordField from './PasswordField.vue'

const props = defineProps<{ email: string; lockedAccount: Credentials | null }>()
const emit = defineEmits<{ open: [recoveryCode: string | null]; cancel: [] }>()

const { state, runAction } = useServerAction()
const email = ref(props.email)
const recoveryCode = ref('')
const newPassword = ref('')
const isStartingOver = ref(false)

function submit() {
  return runAction(async () => {
    const { lockedAccount } = props
    if (isStartingOver.value && lockedAccount !== null) {
      emit('open', await startOver(lockedAccount, newPassword.value))
      return
    }
    await recoverAccount({
      email: email.value,
      recovery_code: recoveryCode.value,
      new_password: newPassword.value,
    })
    emit('open', null)
  })
}
</script>

<template>
  <form class="grid gap-4" @submit.prevent="submit">
    <h2 class="section-title">
      {{ isStartingOver ? translate('Start over') : translate('Open your lessons again') }}
    </h2>
    <p v-if="isStartingOver">
      {{
        translate(
          'This deletes all your lessons, notes, tools and API keys. Without the recovery code nobody can open them.',
        )
      }}
    </p>
    <template v-else>
      <p>
        {{
          translate(
            'Your lessons are locked. Enter the recovery code you saved and choose a new password.',
          )
        }}
      </p>
      <label class="field-label">
        {{ translate('Email') }}
        <input v-model="email" class="text-field" type="email" autocomplete="email" required />
      </label>
      <label class="field-label">
        {{ translate('Recovery code') }}
        <input
          v-model="recoveryCode"
          class="text-field font-mono"
          autocomplete="off"
          autocapitalize="characters"
          spellcheck="false"
          required
        />
      </label>
    </template>
    <PasswordField
      v-model="newPassword"
      :label="translate('New password')"
      purpose="new-password"
    />
    <button type="submit" class="primary-button" :disabled="state.status === 'running'">
      {{ isStartingOver ? translate('Delete everything and start over') : translate('Open') }}
    </button>
    <button
      v-if="lockedAccount"
      type="button"
      class="text-link"
      @click="isStartingOver = !isStartingOver"
    >
      {{ isStartingOver ? translate('I have the code') : translate('I lost the code') }}
    </button>
    <button type="button" class="text-link" @click="emit('cancel')">
      {{ translate('Back to log in') }}
    </button>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </form>
</template>
