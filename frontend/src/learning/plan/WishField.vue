<script setup lang="ts">
import { translate } from '../../localization/translate'
const wish = defineModel<string>({ required: true })
</script>

<template>
  <label class="field-label">
    <span>{{
      translate('What do you want to understand or be able to do? What do you know already?')
    }}</span>
    <textarea
      v-model="wish"
      class="text-field"
      rows="4"
      maxlength="4000"
      :placeholder="translate('Optional. The plan is shaped around this.')"
    ></textarea>
  </label>
</template>
