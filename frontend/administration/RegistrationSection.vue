<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { translate, type TranslationKey } from '../src/localization/translate'
import type { RegistrationPolicy } from '../src/accounts/account'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import { changeRegistrationPolicy, loadRegistrationPolicy } from './administration'

const policyDescriptions: Record<RegistrationPolicy, TranslationKey> = {
  open: 'Anyone can create an account',
  closed: 'Only administrators can add users',
}

const { state, runAction } = useServerAction()
const selectedPolicy = ref<RegistrationPolicy>()

onMounted(() => runAction(reloadPolicy))

async function reloadPolicy() {
  selectedPolicy.value = await loadRegistrationPolicy()
}

function choosePolicy(policy: RegistrationPolicy) {
  return runAction(async () => {
    await changeRegistrationPolicy(policy)
    await reloadPolicy()
  })
}
</script>

<template>
  <section class="grid gap-3">
    <h2 class="section-title">{{ translate('Registration') }}</h2>
    <label
      v-for="(description, policy) in policyDescriptions"
      :key="policy"
      class="flex cursor-pointer items-center gap-3"
    >
      <input
        type="radio"
        name="registration_policy"
        class="accent-accent"
        :checked="policy === selectedPolicy"
        @click.prevent="choosePolicy(policy)"
      />
      {{ translate(description) }}
    </label>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </section>
</template>
