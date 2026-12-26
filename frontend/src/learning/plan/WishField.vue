<script setup lang="ts">
const wish = defineModel<string>({ required: true })
</script>

<template>
  <label class="field-label">
    <span>What do you want to understand or be able to do? What do you know already?</span>
    <textarea
      v-model="wish"
      class="text-field"
      rows="4"
      maxlength="4000"
      placeholder="Optional. The plan is shaped around this."
    ></textarea>
  </label>
</template>
