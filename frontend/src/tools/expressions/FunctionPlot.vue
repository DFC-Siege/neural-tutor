<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../../localization/translate'
import { attempt } from '../attempt'
import type { SettingsOf } from '../lesson_tool'
import { formatNumber } from '../number'
import { curveClasses, type Curve } from './curve'
import { parseExpression } from './expression'
import { fitPlotArea, listGridLines, movePlotArea, zoomPlotArea } from './plot'
import PlotCanvas from './PlotCanvas.vue'

const props = defineProps<{ settings: SettingsOf<'function_plot'> }>()

const directions = [
  { name: 'left', symbol: '←', horizontal: -1, vertical: 0 },
  { name: 'right', symbol: '→', horizontal: 1, vertical: 0 },
  { name: 'up', symbol: '↑', horizontal: 0, vertical: 1 },
  { name: 'down', symbol: '↓', horizontal: 0, vertical: -1 },
]

const expressionTexts = ref(
  props.settings.expressions
    .slice(0, curveClasses.length)
    .map((text) => text.replace(/^\s*(y|f\(x\))\s*=/, '')),
)
const sliderValues = ref<Record<string, number>>({})

const parsedExpressions = computed(() =>
  expressionTexts.value.map((text) => attempt(() => parseExpression(text))),
)
const sliderNames = computed(() => {
  const names = parsedExpressions.value.flatMap((parsed) =>
    parsed.status === 'succeeded' ? parsed.value.variables : [],
  )
  return [...new Set(names)].filter((name) => name !== 'x')
})
const curves = computed<Curve[]>(() =>
  parsedExpressions.value.flatMap((parsed, index) => {
    const classes = curveClasses[index]
    if (parsed.status === 'failed' || classes === undefined) {
      return []
    }
    const sliders = Object.fromEntries(sliderNames.value.map((name) => [name, readSlider(name)]))
    return {
      ...classes,
      text: (expressionTexts.value[index] ?? '').trim(),
      calculate: (x: number) => parsed.value.evaluate({ ...sliders, x }),
    }
  }),
)
const area = ref(fitCurves())

function fitCurves() {
  const calculations = curves.value.map(({ calculate }) => calculate)
  return fitPlotArea(calculations, -10, 10)
}

function move(horizontalSteps: number, verticalSteps: number) {
  const { left, right, bottom, top } = area.value
  const distanceX = ((right - left) / 8) * horizontalSteps
  const distanceY = ((top - bottom) / 8) * verticalSteps
  area.value = movePlotArea(area.value, distanceX, distanceY)
}

function readSlider(name: string) {
  return sliderValues.value[name] ?? 1
}
</script>

<template>
  <div class="grid gap-3">
    <div v-for="(_, index) in expressionTexts" :key="index" class="grid gap-1">
      <label class="flex items-center gap-2">
        <span class="whitespace-nowrap">y =</span>
        <input v-model="expressionTexts[index]" class="text-field w-full" autocapitalize="off" />
        <button
          v-if="expressionTexts.length > 1"
          type="button"
          class="icon-button"
          :aria-label="translate('Remove this graph')"
          @click="expressionTexts.splice(index, 1)"
        >
          ×
        </button>
      </label>
      <p v-if="parsedExpressions[index]?.status === 'failed'" class="text-sm text-error">
        {{ parsedExpressions[index].message }}
      </p>
    </div>
    <label v-for="name in sliderNames" :key="name" class="flex items-center gap-3">
      <span class="min-w-16">{{ name }} = {{ formatNumber(readSlider(name)) }}</span>
      <input
        type="range"
        min="-10"
        max="10"
        step="0.1"
        class="w-full accent-accent"
        :value="readSlider(name)"
        @input="sliderValues[name] = Number(($event.target as HTMLInputElement).value)"
      />
    </label>
    <PlotCanvas v-model:area="area" :curves="curves" />
    <div class="flex flex-wrap gap-2">
      <button type="button" class="button" @click="area = zoomPlotArea(area, 0.5)">
        {{ translate('Zoom in') }}
      </button>
      <button type="button" class="button" @click="area = zoomPlotArea(area, 2)">
        {{ translate('Zoom out') }}
      </button>
      <button type="button" class="button" @click="area = fitCurves()">
        {{ translate('Fit') }}
      </button>
      <button
        v-for="{ name, symbol, horizontal, vertical } in directions"
        :key="name"
        type="button"
        class="button"
        :aria-label="translate('Move {name}', { name })"
        @click="move(horizontal, vertical)"
      >
        {{ symbol }}
      </button>
      <button
        v-if="expressionTexts.length < curveClasses.length"
        type="button"
        class="button"
        @click="expressionTexts.push('x')"
      >
        {{ translate('Add a graph') }}
      </button>
    </div>
    <details>
      <summary class="cursor-pointer text-muted">{{ translate('Table of values') }}</summary>
      <div class="overflow-x-auto">
        <table class="mt-2 text-right text-sm tabular-nums">
          <thead>
            <tr>
              <th class="px-3 py-1">x</th>
              <th v-for="(curve, index) in curves" :key="index" class="px-3 py-1">
                {{ curve.text }}
              </th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="x in listGridLines(area.left, area.right)" :key="x">
              <td class="px-3 py-1">{{ formatNumber(x) }}</td>
              <td v-for="(curve, index) in curves" :key="index" class="px-3 py-1">
                {{ formatNumber(curve.calculate(x)) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </details>
  </div>
</template>
