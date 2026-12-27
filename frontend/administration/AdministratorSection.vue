<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { translate } from '../src/localization/translate'
import type { Credentials } from '../src/accounts/account'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import {
  addAdministrator,
  deleteAdministrator,
  loadAdministrators,
  type Administrator,
} from './administration'
import CredentialsForm from './CredentialsForm.vue'

defineProps<{ currentAdministrator: Administrator }>()

const { state, runAction } = useServerAction()
const administrators = ref<Administrator[]>([])

onMounted(() => runAction(reloadAdministrators))

async function reloadAdministrators() {
  administrators.value = await loadAdministrators()
}

function add(credentials: Credentials) {
  return runAction(async () => {
    await addAdministrator(credentials)
    await reloadAdministrators()
  })
}

function confirmDeletion({ id, email }: Administrator) {
  if (window.confirm(translate('Remove administrator {email}?', { email }))) {
    return runAction(async () => {
      await deleteAdministrator(id)
      await reloadAdministrators()
    })
  }
}
</script>

<template>
  <section class="grid gap-4">
    <h2 class="section-title">{{ translate('Administrators') }}</h2>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <ul class="grid gap-2">
      <li
        v-for="administrator in administrators"
        :key="administrator.id"
        class="flex items-center justify-between"
      >
        {{ administrator.email }}
        <span v-if="administrator.id === currentAdministrator.id" class="text-muted">{{
          translate('You')
        }}</span>
        <button v-else type="button" class="icon-button" @click="confirmDeletion(administrator)">
          {{ translate('Remove') }}
        </button>
      </li>
    </ul>
    <h3 class="font-semibold">{{ translate('Add an administrator') }}</h3>
    <CredentialsForm
      :submit-label="translate('Add administrator')"
      password-autocomplete="new-password"
      :submit="add"
    />
  </section>
</template>
