<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { applyLanguage, saveLanguage, shownChoice } from '../localization/language'
import LanguageSelect from '../localization/LanguageSelect.vue'
import { translate, type LanguageCode } from '../localization/translate'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import { loadRegistrationPolicy, logIn, register, type RegistrationPolicy } from './account'

type AccountForm = 'log_in' | 'register'

const router = useRouter()
const { state, runAction } = useServerAction()
const selectedForm = ref<AccountForm>('log_in')
const email = ref('')
const password = ref('')
const hasChosenLanguage = ref(false)
const registrationPolicy = ref<RegistrationPolicy>()

const formTexts = {
  log_in: { title: 'Log in', alternative: 'Create an account', autocomplete: 'current-password' },
  register: {
    title: 'Create account',
    alternative: 'I already have an account',
    autocomplete: 'new-password',
  },
} as const
const texts = computed(() => formTexts[selectedForm.value])

onMounted(() =>
  runAction(async () => {
    registrationPolicy.value = await loadRegistrationPolicy()
  }),
)

function switchForm() {
  selectedForm.value = selectedForm.value === 'log_in' ? 'register' : 'log_in'
}

async function chooseLanguage(language: LanguageCode | null) {
  await applyLanguage(language)
  hasChosenLanguage.value = true
}

function submit() {
  return runAction(async () => {
    const language = shownChoice.value
    const credentials = { email: email.value, password: password.value }
    if (selectedForm.value === 'log_in') {
      await logIn(credentials)
    } else {
      await register(credentials)
    }
    const isRemembered = selectedForm.value === 'register' && language !== null
    if (hasChosenLanguage.value || isRemembered) {
      await saveLanguage(language)
    }
    await router.push({ name: selectedForm.value === 'log_in' ? 'home' : 'settings' })
  })
}
</script>

<template>
  <main class="form-page">
    <h1 class="page-title">Neural Tutor</h1>
    <p class="my-4">
      {{ translate('Pick a subject, keep asking why, and watch your knowledge grow.') }}
    </p>
    <form class="grid gap-4" @submit.prevent="submit">
      <label class="field-label">
        {{ translate('Email') }}
        <input
          v-model="email"
          class="text-field"
          type="email"
          autocomplete="email"
          required
          autofocus
        />
      </label>
      <label class="field-label">
        {{ translate('Password') }}
        <input
          v-model="password"
          class="text-field"
          type="password"
          :autocomplete="texts.autocomplete"
          minlength="12"
          required
        />
        <small v-if="selectedForm === 'register'" class="text-muted">{{
          translate('At least 12 characters')
        }}</small>
      </label>
      <button type="submit" class="primary-button" :disabled="state.status === 'running'">
        {{ translate(texts.title) }}
      </button>
      <button
        v-if="registrationPolicy === 'open'"
        type="button"
        class="text-link"
        @click="switchForm"
      >
        {{ translate(texts.alternative) }}
      </button>
      <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    </form>
    <LanguageSelect
      :is-disabled="state.status === 'running'"
      class="mt-8"
      :language="shownChoice"
      @choose="runAction(() => chooseLanguage($event))"
    />
  </main>
</template>
