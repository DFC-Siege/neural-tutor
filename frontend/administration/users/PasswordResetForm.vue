<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../../src/localization/translate'
import { useServerAction } from '../../src/server/server_action'
import ActionFeedback from '../../src/user_interface/ActionFeedback.vue'
import { changeUserPassword } from '../administration'

type FormState = { status: 'closed' } | { status: 'open'; password: string }

const props = defineProps<{ userId: string }>()

const { state, runAction } = useServerAction()
const formState = ref<FormState>({ status: 'closed' })

function save(password: string) {
  return runAction(async () => {
    await changeUserPassword(props.userId, password)
    formState.value = { status: 'closed' }
  })
}
</script>

<template>
  <button
    v-if="formState.status === 'closed'"
    type="button"
    class="button"
    @click="formState = { status: 'open', password: '' }"
  >
    {{ translate('Reset password') }}
  </button>
  <form v-else class="flex w-full flex-wrap gap-2" @submit.prevent="save(formState.password)">
    <p class="w-full text-sm text-muted">
      {{
        translate(
          'Their lessons stay locked until they enter their recovery code. Without it they have to start over.',
        )
      }}
    </p>
    <input
      v-model="formState.password"
      type="password"
      class="text-field min-w-0 flex-1"
      :placeholder="translate('New password, at least 12 characters')"
      :aria-label="translate('New password')"
      autocomplete="new-password"
      minlength="12"
      required
    />
    <button type="submit" class="primary-button">{{ translate('Save') }}</button>
    <button type="button" class="button" @click="formState = { status: 'closed' }">
      {{ translate('Cancel') }}
    </button>
    <ActionFeedback class="w-full" :state="state" :running-message="translate('One moment…')" />
  </form>
</template>
