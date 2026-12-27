<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../../localization/translate'
import { formatNumber } from '../number'
import type { Curve } from './curve'
import { describeCurve, listGridLines, movePlotArea, type PlotArea } from './plot'

const props = defineProps<{ curves: Curve[] }>()
const area = defineModel<PlotArea>('area', { required: true })

const width = 640
const height = 400

const canvas = ref<SVGSVGElement>()
const pointerX = ref<number>()

const verticalLines = computed(() => listGridLines(area.value.left, area.value.right))
const horizontalLines = computed(() => listGridLines(area.value.bottom, area.value.top))
const measuredX = computed(() =>
  pointerX.value === undefined
    ? undefined
    : area.value.left + (pointerX.value / width) * (area.value.right - area.value.left),
)
const measuredPoints = computed(() => {
  const x = measuredX.value
  return x === undefined ? [] : props.curves.map((curve) => ({ curve, y: curve.calculate(x) }))
})

function horizontalPosition(x: number) {
  return ((x - area.value.left) / (area.value.right - area.value.left)) * width
}

function verticalPosition(y: number) {
  return ((area.value.top - y) / (area.value.top - area.value.bottom)) * height
}

function followPointer(event: PointerEvent) {
  const bounds = canvas.value?.getBoundingClientRect()
  if (bounds === undefined) {
    return
  }
  pointerX.value = ((event.clientX - bounds.left) / bounds.width) * width
  if (event.buttons === 1 && event.pointerType === 'mouse') {
    const { left, right, bottom, top } = area.value
    const distanceX = (-event.movementX / bounds.width) * (right - left)
    const distanceY = (event.movementY / bounds.height) * (top - bottom)
    area.value = movePlotArea(area.value, distanceX, distanceY)
  }
}
</script>

<template>
  <div class="grid gap-2">
    <svg
      ref="canvas"
      :viewBox="`0 0 ${width} ${height}`"
      class="w-full cursor-crosshair touch-pan-y rounded-control border border-border bg-surface select-none"
      role="img"
      :aria-label="
        translate('Graph of {formulas}', { formulas: curves.map(({ text }) => text).join(', ') })
      "
      @pointermove="followPointer"
      @pointerdown="followPointer"
      @pointerleave="pointerX = undefined"
    >
      <g class="fill-muted text-xs">
        <template v-for="x in verticalLines" :key="x">
          <line
            :x1="horizontalPosition(x)"
            :x2="horizontalPosition(x)"
            y1="0"
            :y2="height"
            :class="x === 0 ? 'stroke-muted' : 'stroke-border'"
          />
          <text :x="horizontalPosition(x) + 4" :y="height - 6">{{ formatNumber(x) }}</text>
        </template>
        <template v-for="y in horizontalLines" :key="y">
          <line
            x1="0"
            :x2="width"
            :y1="verticalPosition(y)"
            :y2="verticalPosition(y)"
            :class="y === 0 ? 'stroke-muted' : 'stroke-border'"
          />
          <text x="4" :y="verticalPosition(y) - 4">{{ formatNumber(y) }}</text>
        </template>
      </g>
      <path
        v-for="(curve, index) in curves"
        :key="index"
        :d="describeCurve(curve.calculate, area, width, height)"
        class="fill-none stroke-2"
        :class="curve.strokeClass"
      />
      <template v-if="measuredX !== undefined">
        <line :x1="pointerX" :x2="pointerX" y1="0" :y2="height" class="stroke-muted" />
        <template v-for="({ curve, y }, index) in measuredPoints" :key="index">
          <circle
            v-if="Number.isFinite(y)"
            :cx="pointerX"
            :cy="verticalPosition(y)"
            r="4"
            class="fill-surface stroke-2"
            :class="curve.strokeClass"
          />
        </template>
      </template>
    </svg>
    <ul class="flex flex-wrap gap-x-4 gap-y-1 text-sm">
      <li v-for="(curve, index) in curves" :key="index" class="flex items-center gap-2">
        <span class="h-0.5 w-4" :class="curve.backgroundClass"></span>
        <span class="wrap-anywhere">y = {{ curve.text }}</span>
        <span v-if="measuredX !== undefined" class="text-muted">
          = {{ formatNumber(curve.calculate(measuredX), 4) }}, x =
          {{ formatNumber(measuredX, 3) }}
        </span>
      </li>
    </ul>
  </div>
</template>
