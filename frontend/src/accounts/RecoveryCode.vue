<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { confirmRecoveryCode } from './password'

const props = defineProps<{ code: string }>()
const emit = defineEmits<{ confirm: [] }>()

const { state, runAction } = useServerAction()
const isSaved = ref(false)
const isCopied = ref(false)
const canCopy = window.isSecureContext
const download = `data:text/plain;charset=utf-8,${encodeURIComponent(`Neural Tutor\n${props.code}\n`)}`

function confirm() {
  return runAction(async () => {
    await confirmRecoveryCode()
    emit('confirm')
  })
}

async function copyCode() {
  await navigator.clipboard.writeText(props.code)
  isCopied.value = true
}
</script>

<template>
  <section class="grid gap-4">
    <h2 class="section-title">{{ translate('Your recovery code') }}</h2>
    <p>
      {{
        translate(
          'Your lessons are locked with your password, so nobody else can read them. If you forget your password, only this code can open them.',
        )
      }}
    </p>
    <code
      class="rounded-control border border-highlight p-content text-center text-lg wrap-anywhere"
      >{{ code }}</code
    >
    <div class="flex flex-wrap gap-2">
      <button v-if="canCopy" type="button" class="button" @click="copyCode">
        {{ isCopied ? translate('Copied') : translate('Copy') }}
      </button>
      <a class="button" :href="download" download="neural-tutor-recovery-code.txt">
        {{ translate('Download') }}
      </a>
    </div>
    <p class="font-semibold">
      {{
        translate(
          'Keep it somewhere safe. It is not shown again, and without the password and the code your lessons are lost for good.',
        )
      }}
    </p>
    <label class="flex items-center gap-2">
      <input v-model="isSaved" type="checkbox" />
      {{ translate('I saved the code') }}
    </label>
    <button
      type="button"
      class="primary-button justify-self-start"
      :disabled="!isSaved || state.status === 'running'"
      @click="confirm"
    >
      {{ translate('Continue') }}
    </button>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </section>
</template>
