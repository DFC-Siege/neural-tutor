<script setup lang="ts">
import { computed, watch } from 'vue'
import { translate, translateIfKnown, type TranslationKey } from '../localization/translate'
import {
  appearance,
  defaultAppearance,
  fontFamilies,
  readCurrentColors,
  type ColorChoice,
} from './appearance'
import { appearanceSaving } from './account_appearance'
import { colorNames, themePresets, type ColorName } from './theme_presets'

const colorLabels: Record<ColorName, TranslationKey> = {
  background: 'Background',
  surface: 'Surfaces',
  content: 'Text',
  muted: 'Secondary text',
  border: 'Borders',
  accent: 'Accent',
  'on-accent': 'Text on accent',
  error: 'Errors',
  highlight: 'Bookmarks',
}

const { problem: savingProblem, schedule } = appearanceSaving
watch(appearance, schedule, { deep: true })

const currentColors = computed(() => {
  const choice = appearance.value.colorChoice
  return choice.source === 'custom' ? choice.colors : undefined
})

function isChosen(presetName: string): boolean {
  const choice = appearance.value.colorChoice
  return choice.source === 'preset' && choice.presetName === presetName
}

function chooseColors(choice: ColorChoice) {
  appearance.value.colorChoice = choice
}

function changeColor(name: ColorName, event: Event) {
  if (event.target instanceof HTMLInputElement && currentColors.value !== undefined) {
    chooseColors({
      source: 'custom',
      colors: { ...currentColors.value, [name]: event.target.value },
    })
  }
}
</script>

<template>
  <div class="grid gap-6">
    <div class="grid grid-cols-[repeat(auto-fill,minmax(var(--container-preset),1fr))] gap-3">
      <button
        type="button"
        class="button text-left aria-pressed:outline-2 aria-pressed:outline-accent"
        :aria-pressed="appearance.colorChoice.source === 'system'"
        @click="chooseColors({ source: 'system' })"
      >
        {{ translate('Follow my system') }}
      </button>
      <button
        v-for="{ name, colors } in themePresets"
        :key="name"
        type="button"
        class="button flex items-center justify-between gap-2 text-left aria-pressed:outline-2 aria-pressed:outline-accent"
        :aria-pressed="isChosen(name)"
        :style="{
          background: colors.background,
          color: colors.content,
          borderColor: colors.border,
        }"
        @click="chooseColors({ source: 'preset', presetName: name })"
      >
        {{ name }}
        <span class="flex gap-1" aria-hidden="true">
          <span
            v-for="color in [colors.accent, colors.highlight, colors.error]"
            :key="color"
            class="size-3 rounded-full"
            :style="{ background: color }"
          ></span>
        </span>
      </button>
      <button
        type="button"
        class="button text-left aria-pressed:outline-2 aria-pressed:outline-accent"
        :aria-pressed="appearance.colorChoice.source === 'custom'"
        @click="chooseColors({ source: 'custom', colors: readCurrentColors() })"
      >
        {{ translate('Customize these colors…') }}
      </button>
    </div>

    <div
      v-if="currentColors"
      class="grid grid-cols-[repeat(auto-fill,minmax(var(--container-preset),1fr))] gap-3"
    >
      <label v-for="name in colorNames" :key="name" class="flex items-center gap-3">
        <input
          type="color"
          class="size-10 cursor-pointer"
          :value="currentColors[name]"
          @input="changeColor(name, $event)"
        />
        {{ translate(colorLabels[name]) }}
      </label>
    </div>

    <label class="field-label">
      {{ translate('Rounding') }}
      <input
        v-model.number="appearance.roundingInRem"
        type="range"
        min="0"
        max="1.25"
        step="0.125"
        class="accent-accent"
      />
    </label>
    <label class="field-label">
      {{ translate('Spacing') }}
      <input
        v-model.number="appearance.spacingInRem"
        type="range"
        min="0.2"
        max="0.325"
        step="0.0125"
        class="accent-accent"
      />
    </label>
    <label class="field-label">
      {{ translate('Font') }}
      <select v-model="appearance.fontFamily" class="text-field">
        <option v-for="(_, name) in fontFamilies" :key="name" :value="name">
          {{ translateIfKnown(name) }}
        </option>
      </select>
    </label>
    <button
      type="button"
      class="button justify-self-start"
      @click="appearance = { ...defaultAppearance }"
    >
      {{ translate('Reset appearance') }}
    </button>
    <p v-if="savingProblem" class="text-error" role="alert">{{ savingProblem }}</p>
  </div>
</template>
