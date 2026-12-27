<script setup lang="ts">
import { translate } from '../localization/translate'
import ModelPurposeSelect from '../language_models/ModelPurposeSelect.vue'
</script>

<template>
  <ModelPurposeSelect
    purpose="tool_building"
    :label="translate('Make tools with')"
    :empty-label="translate('Do not make tools')"
    :is-suitable="() => true"
  >
    {{
      translate(
        'When a lesson needs an interactive tool that does not exist yet, this model programs it in the background. Later lessons can use it again. Choose a model that programs well, because small models often make tools that do not work.',
      )
    }}
  </ModelPurposeSelect>
</template>
