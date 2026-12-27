<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { describeTasks, providerNames } from '../../src/language_models/language_model_connection'
import { translate } from '../../src/localization/translate'
import { useServerAction } from '../../src/server/server_action'
import ActionFeedback from '../../src/user_interface/ActionFeedback.vue'
import {
  changeDefaultModel,
  deleteSharedModel,
  loadSharedModels,
  type ManagedSharedModel,
} from '../administration'
import SharedModelForm from './SharedModelForm.vue'

type FormState =
  { status: 'closed' } | { status: 'adding' } | { status: 'editing'; model: ManagedSharedModel }

const { state, runAction } = useServerAction()
const sharedModels = ref<ManagedSharedModel[]>([])
const formState = ref<FormState>({ status: 'closed' })

onMounted(() => runAction(reloadModels))

async function reloadModels() {
  sharedModels.value = await loadSharedModels()
}

function closeForm() {
  formState.value = { status: 'closed' }
}

function toggleDefault(model: ManagedSharedModel) {
  return runAction(async () => {
    await changeDefaultModel(model)
    await reloadModels()
  })
}

function confirmDeletion({ id }: ManagedSharedModel) {
  if (
    window.confirm(translate('Stop sharing this model? Everyone who uses it needs another one.'))
  ) {
    return runAction(async () => {
      await deleteSharedModel(id)
      await reloadModels()
    })
  }
}
</script>

<template>
  <section class="grid grid-cols-1 gap-5">
    <h1 class="page-title">{{ translate('Language models') }}</h1>
    <p class="text-muted">
      {{
        translate(
          'Share language models with users who have no key of their own. You choose who may use which model on the page with users.',
        )
      }}
    </p>
    <p class="text-muted">
      {{
        translate(
          'Users who added the default model start with it, until they choose another model themselves.',
        )
      }}
    </p>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <template v-if="formState.status === 'closed'">
      <ul v-if="sharedModels.length > 0" class="grid grid-cols-1 gap-2">
        <li
          v-for="model in sharedModels"
          :key="model.id"
          class="flex flex-wrap items-center gap-3 rounded-control border border-border bg-surface px-control-x py-control-y"
        >
          <div class="grid flex-1">
            <span>
              {{ model.name ?? model.connection.model_name }}
              <small v-if="model.is_default" class="text-accent">{{ translate('Default') }}</small>
            </span>
            <small class="text-muted">
              {{ translate(providerNames[model.connection.provider]) }} ·
              {{ model.connection.model_name }}
            </small>
            <small class="text-muted">
              {{ describeTasks(model.tasks) }} ·
              {{
                translate('{count} requests per user each month', {
                  count: model.monthly_request_limit,
                })
              }}
            </small>
          </div>
          <button
            v-if="model.tasks.includes('lessons')"
            type="button"
            class="icon-button"
            @click="toggleDefault(model)"
          >
            {{ translate(model.is_default ? 'No longer the default' : 'Make this the default') }}
          </button>
          <button
            type="button"
            class="icon-button"
            @click="formState = { status: 'editing', model }"
          >
            {{ translate('Edit') }}
          </button>
          <button type="button" class="icon-button" @click="confirmDeletion(model)">
            {{ translate('Stop sharing') }}
          </button>
        </li>
      </ul>
      <button
        type="button"
        class="button justify-self-start"
        @click="formState = { status: 'adding' }"
      >
        {{ translate('Share a language model') }}
      </button>
    </template>
    <SharedModelForm
      v-else
      :saved-model="formState.status === 'editing' ? formState.model : null"
      :reload="reloadModels"
      @close="closeForm"
    />
  </section>
</template>
