<script setup lang="ts">
import { useId } from 'vue'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'

defineProps<{ options: string[] }>()
const selectedOption = defineModel<number | undefined>({ required: true })
const groupName = useId()
</script>

<template>
  <div class="grid gap-2">
    <label
      v-for="(option, index) in options"
      :key="index"
      class="flex cursor-pointer items-center gap-3 rounded-control border border-border bg-surface px-control-x py-control-y has-checked:border-accent"
    >
      <input
        v-model="selectedOption"
        type="radio"
        class="accent-accent"
        :name="groupName"
        :value="index"
        required
      />
      <InlineMarkdown :text="option" />
    </label>
  </div>
</template>
