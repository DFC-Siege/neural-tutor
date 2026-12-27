<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  createAccessToken,
  deleteAccessToken,
  loadAccessTokens,
  type AccessToken,
} from './access_token'

const { state, runAction } = useServerAction()
const tokens = ref<AccessToken[]>([])
const name = ref('')
const createdToken = ref<string>()
const serverAddress = `${window.location.origin}/mcp`

onMounted(() => runAction(reloadTokens))

async function reloadTokens() {
  tokens.value = await loadAccessTokens()
}

function create() {
  return runAction(async () => {
    createdToken.value = (await createAccessToken(name.value)).token
    name.value = ''
    await reloadTokens()
  })
}

function confirmDeletion(token: AccessToken) {
  if (window.confirm(translate('Remove the token “{name}”?', { name: token.name }))) {
    return runAction(async () => {
      await deleteAccessToken(token.id)
      await reloadTokens()
    })
  }
}
</script>

<template>
  <div class="grid gap-4">
    <p class="text-muted">
      {{ translate('Let another assistant read and extend your graph through MCP at') }}
      <code class="text-content">{{ serverAddress }}</code>{{
        translate(', with a token as bearer authentication.')
      }}
    </p>
    <ul v-if="tokens.length > 0" class="grid gap-2">
      <li v-for="token in tokens" :key="token.id" class="flex items-center justify-between">
        {{ token.name }}
        <button type="button" class="icon-button" @click="confirmDeletion(token)">
          {{ translate('Remove') }}
        </button>
      </li>
    </ul>
    <div v-if="createdToken" class="grid gap-1 rounded-control border border-highlight p-content">
      {{ translate('Copy this token now. It is not shown again.') }}
      <code class="wrap-anywhere">{{ createdToken }}</code>
    </div>
    <form class="flex gap-2" @submit.prevent="create">
      <input
        v-model="name"
        class="text-field flex-1"
        :placeholder="translate('Name of the assistant')"
        :aria-label="translate('Name of the assistant')"
        required
      />
      <button type="submit" class="button">{{ translate('Create token') }}</button>
    </form>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </div>
</template>
