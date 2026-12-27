<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { describeTasks, findSharedModel, type SharedConnection } from './language_model_connection'

const props = defineProps<{ connection: SharedConnection }>()

const sharedModel = computed(() => findSharedModel(props.connection))
</script>

<template>
  <small v-if="sharedModel" class="text-muted">
    {{ describeTasks(sharedModel.tasks) }} ·
    {{
      translate('{used} of {limit} requests used this month', {
        used: sharedModel.used_request_count,
        limit: sharedModel.monthly_request_limit,
      })
    }}
  </small>
  <small v-else class="text-error">
    {{ translate('This server no longer provides you this language model.') }}
  </small>
</template>
