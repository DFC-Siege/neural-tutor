<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import { loadRegistrationPolicy, logIn, register, type RegistrationPolicy } from './account'

type AccountForm = 'log_in' | 'register'

const router = useRouter()
const { state, runAction } = useServerAction()
const selectedForm = ref<AccountForm>('log_in')
const email = ref('')
const password = ref('')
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

function submit() {
  return runAction(async () => {
    const credentials = { email: email.value, password: password.value }
    if (selectedForm.value === 'log_in') {
      await logIn(credentials)
      await router.push({ name: 'home' })
    } else {
      await register(credentials)
      await router.push({ name: 'settings' })
    }
  })
}
</script>

<template>
  <main class="form-page">
    <h1 class="page-title">Neural Tutor</h1>
    <p class="my-4">Pick a subject, keep asking why, and watch your knowledge grow.</p>
    <form class="grid gap-4" @submit.prevent="submit">
      <label class="field-label">
        Email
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
        Password
        <input
          v-model="password"
          class="text-field"
          type="password"
          :autocomplete="texts.autocomplete"
          minlength="12"
          required
        />
        <small v-if="selectedForm === 'register'" class="text-muted">At least 12 characters</small>
      </label>
      <button type="submit" class="primary-button" :disabled="state.status === 'running'">
        {{ texts.title }}
      </button>
      <button
        v-if="registrationPolicy === 'open'"
        type="button"
        class="text-link"
        @click="switchForm"
      >
        {{ texts.alternative }}
      </button>
      <ActionFeedback :state="state" running-message="One moment…" />
    </form>
  </main>
</template>
