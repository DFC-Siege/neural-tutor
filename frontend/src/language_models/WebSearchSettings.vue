<script setup lang="ts">
import { translate } from '../localization/translate'
import ModelPurposeSelect from './ModelPurposeSelect.vue'
</script>

<template>
  <ModelPurposeSelect
    purpose="web_search"
    :label="translate('Search the web with')"
    :empty-label="translate('No model, only Wikipedia')"
    :is-suitable="({ provider }) => provider !== 'ollama'"
  >
    {{
      translate(
        'This model looks for good pages on new subjects and for published tests. Claude Code and Anthropic can search. For OpenAI compatible services, pick a model with web search.',
      )
    }}
  </ModelPurposeSelect>
</template>
