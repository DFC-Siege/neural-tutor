<script setup lang="ts">
import { onMounted, ref } from 'vue'
import type { Credentials } from '../../src/accounts/account'
import { translate } from '../../src/localization/translate'
import { useServerAction } from '../../src/server/server_action'
import ActionFeedback from '../../src/user_interface/ActionFeedback.vue'
import {
  addUser,
  loadSharedModels,
  loadUsers,
  type ManagedSharedModel,
  type ManagedUser,
} from '../administration'
import CredentialsForm from '../CredentialsForm.vue'
import UserItem from './UserItem.vue'

const { state, runAction } = useServerAction()
const users = ref<ManagedUser[]>([])
const sharedModels = ref<ManagedSharedModel[]>([])
const isAdding = ref(false)

onMounted(() =>
  runAction(async () => {
    sharedModels.value = await loadSharedModels()
    await reloadUsers()
  }),
)

async function reloadUsers() {
  users.value = await loadUsers()
}

function add(credentials: Credentials) {
  return runAction(async () => {
    await addUser(credentials)
    isAdding.value = false
    await reloadUsers()
  })
}
</script>

<template>
  <section class="grid grid-cols-1 gap-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h1 class="page-title">{{ translate('Users') }}</h1>
      <button v-if="!isAdding" type="button" class="button" @click="isAdding = true">
        {{ translate('Add a user') }}
      </button>
    </div>
    <div v-if="isAdding" class="grid gap-3">
      <p class="text-muted">
        {{ translate('They choose their own password when they first log in.') }}
      </p>
      <CredentialsForm
        :submit-label="translate('Add user')"
        password-autocomplete="new-password"
        :submit="add"
        :cancel="() => (isAdding = false)"
      />
    </div>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <ul v-if="users.length > 0" class="grid grid-cols-1 gap-2">
      <UserItem
        v-for="user in users"
        :key="user.id"
        :user="user"
        :shared-models="sharedModels"
        :reload="reloadUsers"
      />
    </ul>
    <p v-else-if="state.status === 'idle'" class="text-muted">{{ translate('No users yet.') }}</p>
  </section>
</template>
