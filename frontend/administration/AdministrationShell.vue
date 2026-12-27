<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { applyLanguage, shownChoice } from '../src/localization/language'
import LanguageSelect from '../src/localization/LanguageSelect.vue'
import { translate } from '../src/localization/translate'
import type { Credentials } from '../src/accounts/account'
import { onUnauthorizedResponse, ServerError } from '../src/server/request'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import { loadCurrentAdministrator, logIn, logOut, type Administrator } from './administration'
import AdministratorSection from './AdministratorSection.vue'
import CredentialsForm from './CredentialsForm.vue'
import RegistrationSection from './RegistrationSection.vue'
import ToolSection from './ToolSection.vue'
import UserSection from './UserSection.vue'

type Session =
  | { status: 'unknown' }
  | { status: 'logged_out' }
  | { status: 'logged_in'; administrator: Administrator }

const { state, runAction } = useServerAction()
const session = ref<Session>({ status: 'unknown' })

onUnauthorizedResponse(() => (session.value = { status: 'logged_out' }))

onMounted(() =>
  runAction(async () => {
    try {
      session.value = { status: 'logged_in', administrator: await loadCurrentAdministrator() }
    } catch (error) {
      if (!(error instanceof ServerError && error.status === 401)) {
        throw error
      }
    }
  }),
)

function startSession(credentials: Credentials) {
  return runAction(async () => {
    session.value = { status: 'logged_in', administrator: await logIn(credentials) }
  })
}

function endSession() {
  return runAction(async () => {
    await logOut()
    session.value = { status: 'logged_out' }
  })
}
</script>

<template>
  <main v-if="session.status === 'logged_in'" class="page grid gap-12">
    <header class="flex flex-wrap items-center justify-between gap-3">
      <h1 class="page-title">{{ translate('Administration') }}</h1>
      <div class="flex items-center gap-3 text-muted">
        {{ session.administrator.email }}
        <button type="button" class="button text-content" @click="endSession">
          {{ translate('Log out') }}
        </button>
      </div>
    </header>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <RegistrationSection />
    <UserSection />
    <ToolSection />
    <AdministratorSection :current-administrator="session.administrator" />
    <LanguageSelect
      class="max-w-form"
      :language="shownChoice"
      :is-disabled="state.status === 'running'"
      @choose="runAction(() => applyLanguage($event))"
    />
  </main>
  <main v-else class="form-page grid gap-4">
    <h1 class="page-title">{{ translate('Administration') }}</h1>
    <CredentialsForm
      v-if="session.status === 'logged_out'"
      :submit-label="translate('Log in')"
      password-autocomplete="current-password"
      :submit="startSession"
    />
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </main>
</template>
