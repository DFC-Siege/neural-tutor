<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { applyLanguage, saveLanguage, shownChoice } from '../localization/language'
import LanguageSelect from '../localization/LanguageSelect.vue'
import { type LanguageCode, translate } from '../localization/translate'
import type { Credentials } from './account'
import FirstPasswordForm from './FirstPasswordForm.vue'
import LogInForm from './LogInForm.vue'
import RecoveryCode from './RecoveryCode.vue'
import RecoveryForm from './RecoveryForm.vue'

type Step =
  | { name: 'log_in' }
  | { name: 'recovery'; email: string; lockedAccount: Credentials | null }
  | { name: 'first_password'; credentials: Credentials }
  | { name: 'recovery_code'; code: string; nextPage: NextPage }

type NextPage = 'home' | 'settings'

const router = useRouter()
const step = ref<Step>({ name: 'log_in' })

const chosenLanguage = ref<LanguageCode | null>()
const rememberedLanguage = shownChoice.value ?? undefined

async function chooseLanguage(language: LanguageCode | null) {
  await applyLanguage(language)
  chosenLanguage.value = language
}

async function open(recoveryCode: string | null, isNew = false) {
  const isLanguageChosen = chosenLanguage.value !== undefined
  const language = isLanguageChosen || !isNew ? chosenLanguage.value : rememberedLanguage
  if (language !== undefined) {
    await saveLanguage(language).catch(() => undefined)
  }
  const nextPage = isNew ? 'settings' : 'home'
  if (recoveryCode === null) {
    await router.push({ name: nextPage })
  } else {
    step.value = { name: 'recovery_code', code: recoveryCode, nextPage }
  }
}
</script>

<template>
  <main class="form-page">
    <h1 class="page-title">Neural Tutor</h1>
    <p class="my-4">
      {{ translate('Pick a subject, keep asking why, and watch your knowledge grow.') }}
    </p>
    <LogInForm
      v-if="step.name === 'log_in'"
      @open="open"
      @locked="step = { name: 'recovery', email: $event.email, lockedAccount: $event }"
      @temporary="step = { name: 'first_password', credentials: $event }"
      @forgotten="step = { name: 'recovery', email: $event, lockedAccount: null }"
    />
    <RecoveryForm
      v-else-if="step.name === 'recovery'"
      :email="step.email"
      :locked-account="step.lockedAccount"
      @open="open($event)"
      @cancel="step = { name: 'log_in' }"
    />
    <FirstPasswordForm
      v-else-if="step.name === 'first_password'"
      :credentials="step.credentials"
      @open="open($event)"
    />
    <RecoveryCode v-else :code="step.code" @confirm="router.push({ name: step.nextPage })" />
    <LanguageSelect
      v-if="step.name !== 'recovery_code'"
      :is-disabled="false"
      class="mt-8"
      :language="shownChoice"
      @choose="chooseLanguage"
    />
  </main>
</template>
