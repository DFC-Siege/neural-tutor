<script setup lang="ts">
import { ref } from 'vue'
import {
  taskNames,
  type LanguageModelProvider,
  type ModelTask,
  type NamedConnection,
} from '../../src/language_models/language_model_connection'
import LanguageModelForm from '../../src/language_models/LanguageModelForm.vue'
import { translate } from '../../src/localization/translate'
import {
  addSharedModel,
  changeSharedModel,
  type ManagedSharedModel,
  type SharedModelSettings,
} from '../administration'

const availableProviders: LanguageModelProvider[] = ['anthropic', 'open_ai_compatible']

const props = defineProps<{ savedModel: ManagedSharedModel | null; reload: () => Promise<void> }>()
defineEmits<{ close: [] }>()

const tasks = ref<ModelTask[]>(props.savedModel?.tasks ?? ['lessons'])
const monthlyRequestLimit = ref(props.savedModel?.monthly_request_limit ?? 100)

async function save(model: NamedConnection) {
  const settings: SharedModelSettings = {
    ...model,
    tasks: tasks.value,
    monthly_request_limit: monthlyRequestLimit.value,
  }
  await (props.savedModel === null
    ? addSharedModel(settings)
    : changeSharedModel(props.savedModel.id, settings))
  await props.reload()
}
</script>

<template>
  <LanguageModelForm
    :saved-connection="savedModel?.connection ?? null"
    :saved-name="savedModel?.name ?? null"
    :available-providers="availableProviders"
    :key-notice="
      translate(
        'The key is never shown again, but someone with full access to the server or a backup can read it. Use a separate key with a low spending limit.',
      )
    "
    :save="save"
    @close="$emit('close')"
  >
    <fieldset class="grid gap-2">
      <legend class="mb-2">{{ translate('May be used for') }}</legend>
      <label
        v-for="(name, task) in taskNames"
        :key="task"
        class="flex cursor-pointer items-center gap-3"
      >
        <input v-model="tasks" type="checkbox" class="accent-accent" :value="task" />
        {{ translate(name) }}
      </label>
    </fieldset>
    <label class="field-label">
      {{ translate('Requests per user each month') }}
      <input
        v-model.number="monthlyRequestLimit"
        class="text-field"
        type="number"
        min="1"
        max="1000000"
        required
      />
      <small class="text-muted">
        {{
          translate(
            'A new lesson takes one to six requests, depending on what the user turned on. When a model also gives lessons, checking lessons and making tools use at most half of its limit.',
          )
        }}
      </small>
    </label>
  </LanguageModelForm>
</template>
