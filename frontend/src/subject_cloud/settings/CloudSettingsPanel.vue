<script setup lang="ts">
import { computed } from 'vue'
import { translate, type TranslationKey } from '../../localization/translate'
import {
  changeCloudSettings,
  cloudSettings,
  cloudSettingsSaving,
  defaultCloudSettings,
  type CloudSettingName,
} from './cloud_settings'

const labels: Record<CloudSettingName, TranslationKey> = {
  space: 'Space between subjects',
  pullBetweenRelated: 'Pull between what is related',
  movement: 'Movement',
  pushBetweenGroups: 'Push between large groups',
  pushBetweenUnrelated: 'Push between unrelated subjects',
  holdGroupsTogether: 'Hold groups together',
}
const mainSettings = ['space', 'pullBetweenRelated', 'movement'] as const
const furtherSettings = ['pushBetweenGroups', 'pushBetweenUnrelated', 'holdGroupsTogether'] as const

const { problem } = cloudSettingsSaving
const areDefault = computed(
  () => JSON.stringify(cloudSettings.value) === JSON.stringify(defaultCloudSettings),
)

function change(name: CloudSettingName, event: Event) {
  if (event.target instanceof HTMLInputElement) {
    changeCloudSettings({ ...cloudSettings.value, [name]: event.target.valueAsNumber })
  }
}
</script>

<template>
  <div
    class="absolute right-3 bottom-16 grid max-h-[calc(100%-6rem)] w-72 max-w-[calc(100%-1.5rem)] gap-4 overflow-y-auto rounded-control border border-border bg-surface p-4"
  >
    <label v-for="name in mainSettings" :key="name" class="grid gap-1 text-sm">
      {{ translate(labels[name]) }}
      <input
        type="range"
        min="0"
        max="100"
        class="accent-accent"
        :value="cloudSettings[name]"
        @input="change(name, $event)"
      />
    </label>
    <details class="text-sm">
      <summary class="cursor-pointer text-muted">{{ translate('More') }}</summary>
      <div class="mt-3 grid gap-4">
        <label v-for="name in furtherSettings" :key="name" class="grid gap-1">
          {{ translate(labels[name]) }}
          <input
            type="range"
            min="0"
            max="100"
            class="accent-accent"
            :value="cloudSettings[name]"
            @input="change(name, $event)"
          />
        </label>
      </div>
    </details>
    <button
      type="button"
      class="button justify-self-start text-sm"
      :disabled="areDefault"
      @click="changeCloudSettings({ ...defaultCloudSettings })"
    >
      {{ translate('Reset') }}
    </button>
    <p v-if="problem" class="text-sm text-error" role="alert">{{ problem }}</p>
  </div>
</template>
