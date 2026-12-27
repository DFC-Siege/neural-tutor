<script setup lang="ts">
import { ref } from 'vue'
import { changePassword, renewRecoveryCode } from '../accounts/password'
import PasswordField from '../accounts/PasswordField.vue'
import RecoveryCode from '../accounts/RecoveryCode.vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'

type OpenForm =
  | { name: 'none' }
  | { name: 'password' }
  | { name: 'recovery_code' }
  | { name: 'saved' }
  | { name: 'new_code'; code: string }

const { state, runAction } = useServerAction()
const openForm = ref<OpenForm>({ name: 'none' })
const password = ref('')
const newPassword = ref('')

function submit() {
  return runAction(async () => {
    if (openForm.value.name === 'password') {
      await changePassword(password.value, newPassword.value)
      showForm({ name: 'saved' })
    } else {
      showForm({ name: 'new_code', code: await renewRecoveryCode(password.value) })
    }
  })
}

function showForm(form: OpenForm) {
  openForm.value = form
  password.value = ''
  newPassword.value = ''
}
</script>

<template>
  <div class="grid gap-4">
    <p class="text-muted">
      {{
        translate(
          'Your lessons, notes, images, tools and API keys are locked with your password. Administrators cannot read them. The language model you choose does receive your questions.',
        )
      }}
    </p>
    <RecoveryCode
      v-if="openForm.name === 'new_code'"
      :code="openForm.code"
      @confirm="showForm({ name: 'none' })"
    />
    <form
      v-else-if="openForm.name === 'password' || openForm.name === 'recovery_code'"
      class="grid gap-4"
      @submit.prevent="submit"
    >
      <p>
        {{
          openForm.name === 'recovery_code'
            ? translate('The old code stops working.')
            : translate(
                'You are logged out everywhere else, and other assistants need a new token.',
              )
        }}
      </p>
      <PasswordField
        v-model="password"
        :label="translate('Current password')"
        purpose="current-password"
      />
      <PasswordField
        v-if="openForm.name === 'password'"
        v-model="newPassword"
        :label="translate('New password')"
        purpose="new-password"
      />
      <div class="flex flex-wrap gap-2">
        <button type="submit" class="primary-button" :disabled="state.status === 'running'">
          {{
            openForm.name === 'password'
              ? translate('Change password')
              : translate('Make a new recovery code')
          }}
        </button>
        <button type="button" class="button" @click="showForm({ name: 'none' })">
          {{ translate('Cancel') }}
        </button>
      </div>
    </form>
    <div v-else class="flex flex-wrap items-center gap-2">
      <button type="button" class="button" @click="showForm({ name: 'password' })">
        {{ translate('Change password') }}
      </button>
      <button type="button" class="button" @click="showForm({ name: 'recovery_code' })">
        {{ translate('Make a new recovery code') }}
      </button>
      <p v-if="openForm.name === 'saved'" role="status">
        {{ translate('Your password is changed.') }}
      </p>
    </div>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </div>
</template>
