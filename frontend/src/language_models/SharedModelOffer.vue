<script setup lang="ts">
import { translate } from '../localization/translate'
import type { SharedModel } from './language_model_connection'

defineProps<{ sharedModel: SharedModel; isUsed: boolean; isDisabled: boolean }>()
defineEmits<{ use: [] }>()
</script>

<template>
  <div class="grid justify-items-start gap-2 text-sm text-muted">
    <p v-if="!isUsed" class="text-base text-content">
      {{
        translate('This server provides {name}, so you need no key of your own.', {
          name: sharedModel.name ?? sharedModel.model_name,
        })
      }}
    </p>
    <p>
      {{
        translate('Provided by this server: {used} of {limit} requests used this month.', {
          used: sharedModel.used_request_count,
          limit: sharedModel.monthly_request_limit,
        })
      }}
      {{
        translate(
          'Your questions, lessons and files then go through the account of the administrator, who may be able to read them there.',
        )
      }}
    </p>
    <button
      v-if="!isUsed"
      type="button"
      class="button text-base text-content"
      :disabled="isDisabled"
      @click="$emit('use')"
    >
      {{ translate('Use this model') }}
    </button>
  </div>
</template>
