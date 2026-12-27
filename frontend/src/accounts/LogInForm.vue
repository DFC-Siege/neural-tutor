<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { applyLanguage, saveLanguage, shownChoice } from '../localization/language'
import LanguageSelect from '../localization/LanguageSelect.vue'
import { translate, type LanguageCode } from '../localization/translate'
import { ServerError } from '../server/request'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import {
  loadRegistrationPolicy,
  logIn,
  register,
  type Credentials,
  type RegistrationPolicy,
} from './account'
import PasswordField from './PasswordField.vue'

type AccountForm = 'log_in' | 'register'

const emit = defineEmits<{
  open: [recoveryCode: string | null, isNew: boolean]
  locked: [credentials: Credentials]
  temporary: [credentials: Credentials]
  forgotten: [email: string]
}>()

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
    const isNew = selectedForm.value === 'register'
    const recoveryCode = isNew ? await register(credentials) : await openAccount(credentials)
    if (recoveryCode === undefined) {
      return
    }
    if (hasChosenLanguage.value || (isNew && language !== null)) {
      await saveLanguage(language)
    }
    emit('open', recoveryCode, isNew)
  })
}

async function openAccount(credentials: Credentials) {
  try {
    return await logIn(credentials)
  } catch (error) {
    const status = error instanceof ServerError ? error.status : undefined
    if (status === 423) {
      emit('locked', credentials)
    } else if (status === 428) {
      emit('temporary', credentials)
    } else {
      throw error
    }
  }
}
</script>

<template>
  <div>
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
      <PasswordField
        v-model="password"
        :label="translate('Password')"
        :purpose="texts.autocomplete"
      />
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
      <button
        v-if="selectedForm === 'log_in'"
        type="button"
        class="text-link"
        @click="emit('forgotten', email)"
      >
        {{ translate('I forgot my password') }}
      </button>
      <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    </form>
    <LanguageSelect
      :is-disabled="state.status === 'running'"
      class="mt-8"
      :language="shownChoice"
      @choose="runAction(() => chooseLanguage($event))"
    />
  </div>
</template>
