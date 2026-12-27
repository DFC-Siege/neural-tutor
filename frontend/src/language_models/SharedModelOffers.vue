<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { describeTasks, languageModels, type SharedModel } from './language_model_connection'

defineProps<{ isDisabled: boolean }>()
defineEmits<{ use: [sharedModel: SharedModel] }>()

const sharedModels = computed(() => languageModels.value?.shared_models ?? [])
const unusedModels = computed(() => {
  const usedIds = languageModels.value?.connections.map((connection) =>
    connection.provider === 'shared' ? connection.shared_model_id : undefined,
  )
  return sharedModels.value.filter(({ id }) => !usedIds?.includes(id))
})
</script>

<template>
  <div v-if="sharedModels.length > 0" class="grid gap-3">
    <template v-if="unusedModels.length > 0">
      <p>
        {{
          translate(
            'This server offers these models, which need no key of your own. You choose a model for other tasks than lessons further down this page.',
          )
        }}
      </p>
      <ul class="grid gap-2">
        <li
          v-for="sharedModel in unusedModels"
          :key="sharedModel.id"
          class="flex flex-wrap items-center gap-3 rounded-control border border-dashed border-border px-control-x py-control-y"
        >
          <span class="grid flex-1">
            <span>
              {{ sharedModel.name ?? sharedModel.model_name }}
              <small v-if="sharedModel.is_default" class="text-accent">
                {{ translate('Default') }}
              </small>
            </span>
            <small class="text-muted">
              {{ describeTasks(sharedModel.tasks) }} ·
              {{
                translate('{count} requests each month', {
                  count: sharedModel.monthly_request_limit,
                })
              }}
            </small>
          </span>
          <button
            type="button"
            class="button"
            :disabled="isDisabled"
            @click="$emit('use', sharedModel)"
          >
            {{ translate('Add this model') }}
          </button>
        </li>
      </ul>
    </template>
    <p class="text-sm text-muted">
      {{
        translate(
          'With a model of this server, your questions, lessons and files go through the account of the administrator, who may be able to read them there.',
        )
      }}
    </p>
  </div>
</template>
