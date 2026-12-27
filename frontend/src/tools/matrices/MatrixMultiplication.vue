<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate, type TranslationKey } from '../../localization/translate'
import { attempt } from '../attempt'
import type { SettingsOf } from '../lesson_tool'
import { formatNumber } from '../number'
import { calculateDeterminant, multiplyMatrices, parseMatrix, type Matrix } from './matrix'
import MatrixTable from './MatrixTable.vue'

const props = defineProps<{ settings: SettingsOf<'matrix_multiplication'> }>()

const firstText = ref(splitRows(props.settings.first))
const secondText = ref(splitRows(props.settings.second))
const selectedCell = ref({ row: 0, column: 0 })

const calculation = computed(() =>
  attempt(() => {
    const [first, second] = [parseMatrix(firstText.value), parseMatrix(secondText.value)]
    return { first, second, product: multiplyMatrices(first, second) }
  }),
)
const visibleCell = computed(() => {
  const { row, column } = selectedCell.value
  const isPresent =
    calculation.value.status === 'succeeded' &&
    calculation.value.value.product[row]?.[column] !== undefined
  return isPresent ? selectedCell.value : { row: 0, column: 0 }
})
const steps = computed(() => {
  if (calculation.value.status === 'failed') {
    return ''
  }
  const { first, second, product } = calculation.value.value
  const { row, column } = visibleCell.value
  const terms = (first[row] ?? []).map(
    (value, index) => `${formatFactor(value)} × ${formatFactor(second[index]?.[column] ?? 0)}`,
  )
  return `${terms.join(' + ')} = ${formatNumber(product[row]?.[column] ?? 0)}`
})
const determinants = computed(() => {
  if (calculation.value.status === 'failed') {
    return []
  }
  const { first, second } = calculation.value.value
  return [
    describeDeterminant('Determinant of the first matrix: {value}', first),
    describeDeterminant('Determinant of the second matrix: {value}', second),
  ].flat()
})

function splitRows(text: string) {
  return text.split(/\s*;\s*/).join('\n')
}

function formatFactor(value: number) {
  return value < 0 ? `(${formatNumber(value)})` : formatNumber(value)
}

function describeDeterminant(description: TranslationKey, matrix: Matrix) {
  const determinant = calculateDeterminant(matrix)
  return determinant === undefined
    ? []
    : translate(description, { value: formatNumber(determinant) })
}
</script>

<template>
  <div class="grid gap-4">
    <div class="grid grid-cols-2 gap-3">
      <label class="field-label">
        {{ translate('First matrix') }}
        <textarea v-model="firstText" rows="3" class="text-field"></textarea>
      </label>
      <label class="field-label">
        {{ translate('Second matrix') }}
        <textarea v-model="secondText" rows="3" class="text-field"></textarea>
      </label>
    </div>
    <p class="text-sm text-muted">
      {{ translate('One row per line, with commas between the numbers.') }}
    </p>
    <p v-if="calculation.status === 'failed'" class="text-sm text-error">
      {{ calculation.message }}
    </p>
    <template v-else>
      <div class="flex flex-wrap items-center gap-3">
        <MatrixTable
          :matrix="calculation.value.first"
          :is-highlighted="(row) => row === visibleCell.row"
        />
        <span>×</span>
        <MatrixTable
          :matrix="calculation.value.second"
          :is-highlighted="(_, column) => column === visibleCell.column"
        />
        <span>=</span>
        <MatrixTable
          :matrix="calculation.value.product"
          :is-highlighted="
            (row, column) => row === visibleCell.row && column === visibleCell.column
          "
        >
          <template #default="{ row, column, text }">
            <button
              type="button"
              class="w-full cursor-pointer px-2 py-1 hover:text-accent"
              :title="translate('Show how this is calculated')"
              @click="selectedCell = { row, column }"
            >
              {{ text }}
            </button>
          </template>
        </MatrixTable>
      </div>
      <p aria-live="polite">
        {{
          translate('Row {row}, column {column}: {steps}', {
            row: visibleCell.row + 1,
            column: visibleCell.column + 1,
            steps,
          })
        }}
      </p>
      <p v-for="determinant in determinants" :key="determinant" class="text-sm text-muted">
        {{ determinant }}
      </p>
    </template>
  </div>
</template>
