<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { translate } from '../src/localization/translate'
import { onUnauthorizedResponse } from '../src/server/request'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import { endSession, loadSession, session, showLogIn, startSession } from './administrator_session'
import CredentialsForm from './CredentialsForm.vue'
import { managedTools, reloadTools } from './tools/tool_review'

const { state, runAction } = useServerAction()
const waitingToolCount = computed(() => managedTools.value.waiting_tools.length)
const destinations = [
  { name: 'users', label: 'Users' },
  { name: 'tools', label: 'Tools' },
  { name: 'language_models', label: 'Language models' },
  { name: 'settings', label: 'Settings' },
] as const

onUnauthorizedResponse(showLogIn)

onMounted(() =>
  runAction(async () => {
    await loadSession()
    await prepareNavigation()
  }),
)

async function prepareNavigation() {
  if (session.value.status === 'logged_in') {
    await reloadTools()
  }
}
</script>

<template>
  <div v-if="session.status === 'logged_in'">
    <header
      class="flex flex-wrap items-center justify-between gap-x-5 border-b border-border bg-surface px-bar-x py-2"
    >
      <nav class="flex flex-wrap gap-x-5" :aria-label="translate('Main')">
        <RouterLink
          v-for="{ name, label } in destinations"
          :key="name"
          :to="{ name }"
          class="navigation-link"
          exact-active-class="border-accent! text-content!"
        >
          {{ translate(label) }}
          <span
            v-if="name === 'tools' && waitingToolCount > 0"
            class="rounded-full bg-accent px-2 text-sm text-on-accent"
            :aria-label="translate('Waiting for review: {count}', { count: waitingToolCount })"
            >{{ waitingToolCount }}</span
          >
        </RouterLink>
      </nav>
      <button type="button" class="navigation-link cursor-pointer" @click="runAction(endSession)">
        {{ translate('Log out') }}
      </button>
    </header>
    <main class="page grid grid-cols-1 gap-8">
      <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
      <RouterView />
    </main>
  </div>
  <main v-else class="form-page grid gap-4">
    <h1 class="page-title">{{ translate('Administration') }}</h1>
    <CredentialsForm
      v-if="session.status === 'logged_out'"
      :submit-label="translate('Log in')"
      password-autocomplete="current-password"
      :submit="
        (credentials) =>
          runAction(async () => {
            await startSession(credentials)
            await prepareNavigation()
          })
      "
    />
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </main>
</template>
