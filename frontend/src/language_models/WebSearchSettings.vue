<script setup lang="ts">
import ModelPurposeSelect from './ModelPurposeSelect.vue'
</script>

<template>
  <ModelPurposeSelect
    purpose="web_search"
    label="Search the web with"
    empty-label="No model, only Wikipedia"
    :is-suitable="({ provider }) => provider !== 'ollama'"
  >
    This model looks for good pages on new subjects and for published tests. Claude Code and
    Anthropic can search. For OpenAI compatible services, pick a model with web search.
  </ModelPurposeSelect>
</template>
