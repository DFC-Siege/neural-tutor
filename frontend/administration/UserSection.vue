<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { formatDate, translate } from '../src/localization/translate'
import type { Credentials } from '../src/accounts/account'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import {
  addUser,
  changeUserPassword,
  deleteUser,
  loadUsers,
  type ManagedUser,
} from './administration'
import CredentialsForm from './CredentialsForm.vue'

type PasswordForm = { status: 'closed' } | { status: 'open'; userId: string; password: string }

const { state, runAction } = useServerAction()
const users = ref<ManagedUser[]>([])
const passwordForm = ref<PasswordForm>({ status: 'closed' })

onMounted(() => runAction(reloadUsers))

async function reloadUsers() {
  users.value = await loadUsers()
}

function add(credentials: Credentials) {
  return runAction(async () => {
    await addUser(credentials)
    await reloadUsers()
  })
}

function savePassword(userId: string, password: string) {
  return runAction(async () => {
    await changeUserPassword(userId, password)
    closePasswordForm()
  })
}

function closePasswordForm() {
  passwordForm.value = { status: 'closed' }
}

function confirmDeletion(user: ManagedUser) {
  const consequence = translate('Everything they learned is lost. Number of subjects: {count}.', {
    count: user.subject_count,
  })
  if (window.confirm(`${translate('Delete {email}?', { email: user.email })} ${consequence}`)) {
    return runAction(async () => {
      await deleteUser(user.id)
      await reloadUsers()
    })
  }
}
</script>

<template>
  <section class="grid gap-4">
    <h2 class="section-title">{{ translate('Users') }}</h2>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <ul class="grid gap-2">
      <li
        v-for="user in users"
        :key="user.id"
        class="flex flex-wrap items-center gap-3 rounded-control border border-border bg-surface px-control-x py-control-y"
      >
        <div class="grid flex-1">
          {{ user.email }}
          <small class="text-muted">
            {{
              translate('Since {date} · Subjects: {count}', {
                date: formatDate(user.created_at),
                count: user.subject_count,
              })
            }}
          </small>
        </div>
        <button
          type="button"
          class="icon-button"
          @click="passwordForm = { status: 'open', userId: user.id, password: '' }"
        >
          {{ translate('Reset password') }}
        </button>
        <button type="button" class="icon-button" @click="confirmDeletion(user)">
          {{ translate('Delete') }}
        </button>
        <form
          v-if="passwordForm.status === 'open' && passwordForm.userId === user.id"
          class="flex w-full flex-wrap gap-2"
          @submit.prevent="savePassword(user.id, passwordForm.password)"
        >
          <p class="w-full text-sm text-muted">
            {{
              translate(
                'Their lessons stay locked until they enter their recovery code. Without it they have to start over.',
              )
            }}
          </p>
          <input
            v-model="passwordForm.password"
            type="password"
            class="text-field min-w-0 flex-1"
            :placeholder="translate('New password, at least 12 characters')"
            :aria-label="translate('New password')"
            autocomplete="new-password"
            minlength="12"
            required
          />
          <button type="submit" class="primary-button">{{ translate('Save') }}</button>
          <button type="button" class="button" @click="closePasswordForm">
            {{ translate('Cancel') }}
          </button>
        </form>
      </li>
    </ul>
    <h3 class="font-semibold">{{ translate('Add a user') }}</h3>
    <p class="text-muted">
      {{ translate('They choose their own password when they first log in.') }}
    </p>
    <CredentialsForm
      :submit-label="translate('Add user')"
      password-autocomplete="new-password"
      :submit="add"
    />
  </section>
</template>
