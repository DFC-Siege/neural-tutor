<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import {
  addUser,
  changeUserPassword,
  deleteUser,
  loadUsers,
  type Credentials,
  type ManagedUser,
} from './administration'
import CredentialsForm from './CredentialsForm.vue'

const { state, runAction } = useServerAction()
const users = ref<ManagedUser[]>([])
const userWithNewPassword = ref<ManagedUser>()
const newPassword = ref('')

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

function savePassword(user: ManagedUser) {
  return runAction(async () => {
    await changeUserPassword(user.id, newPassword.value)
    closePasswordForm()
  })
}

function closePasswordForm() {
  userWithNewPassword.value = undefined
  newPassword.value = ''
}

function confirmDeletion(user: ManagedUser) {
  const consequence = `Everything they learned (${user.subject_count} subjects) is lost.`
  if (window.confirm(`Delete ${user.email}? ${consequence}`)) {
    return runAction(async () => {
      await deleteUser(user.id)
      await reloadUsers()
    })
  }
}
</script>

<template>
  <section class="grid gap-4">
    <h2 class="section-title">Users</h2>
    <ActionFeedback :state="state" running-message="One moment…" />
    <ul class="grid gap-2">
      <li
        v-for="user in users"
        :key="user.id"
        class="flex flex-wrap items-center gap-3 rounded-control border border-border bg-surface px-control-x py-control-y"
      >
        <div class="grid flex-1">
          {{ user.email }}
          <small class="text-muted">
            Since {{ new Date(user.created_at).toLocaleDateString() }} ·
            {{ user.subject_count }} subjects
          </small>
        </div>
        <button type="button" class="icon-button" @click="userWithNewPassword = user">
          Reset password
        </button>
        <button type="button" class="icon-button" @click="confirmDeletion(user)">Delete</button>
        <form
          v-if="userWithNewPassword?.id === user.id"
          class="flex w-full gap-2"
          @submit.prevent="savePassword(user)"
        >
          <input
            v-model="newPassword"
            type="password"
            class="text-field min-w-0 flex-1"
            placeholder="New password, at least 12 characters"
            aria-label="New password"
            autocomplete="new-password"
            minlength="12"
            required
          />
          <button type="submit" class="primary-button">Save</button>
          <button type="button" class="button" @click="closePasswordForm">Cancel</button>
        </form>
      </li>
    </ul>
    <h3 class="font-semibold">Add a user</h3>
    <CredentialsForm submit-label="Add user" password-autocomplete="new-password" :submit="add" />
  </section>
</template>
