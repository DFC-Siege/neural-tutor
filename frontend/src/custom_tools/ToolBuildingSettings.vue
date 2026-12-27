<script setup lang="ts">
import ModelPurposeSelect from '../language_models/ModelPurposeSelect.vue'
</script>

<template>
  <ModelPurposeSelect
    purpose="tool_building"
    label="Make tools with"
    empty-label="Do not make tools"
    :is-suitable="() => true"
  >
    When a lesson needs an interactive tool that does not exist yet, this model programs it in the
    background. Later lessons can use it again. Choose a model that programs well, because small
    models often make tools that do not work.
  </ModelPurposeSelect>
</template>
