<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { translate } from '../../localization/translate'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import { attempt } from '../attempt'
import type { SettingsOf } from '../lesson_tool'
import { formatNumber } from '../number'
import { balanceEquation, compareAtoms, parseEquation } from './chemical_equation'
import { calculateMolarMass } from './molecule'

const props = defineProps<{ settings: SettingsOf<'chemical_equation'> }>()

const equationText = ref(props.settings.equation)
const coefficients = ref<number[]>([])

const calculation = computed(() =>
  attempt(() => {
    const equation = parseEquation(equationText.value)
    const molecules = [...equation.reactants, ...equation.products].map((formula) => ({
      formula,
      molarMass: calculateMolarMass(formula),
    }))
    return { equation, molecules, solution: balanceEquation(equation) }
  }),
)
const elementBalances = computed(() =>
  calculation.value.status === 'succeeded'
    ? compareAtoms(calculation.value.value.equation, coefficients.value)
    : [],
)
const isBalanced = computed(
  () =>
    coefficients.value.every((coefficient) => Number.isInteger(coefficient) && coefficient > 0) &&
    elementBalances.value.every(({ before, after }) => before === after),
)

watch(
  equationText,
  () => {
    coefficients.value =
      calculation.value.status === 'succeeded' ? calculation.value.value.molecules.map(() => 1) : []
  },
  { immediate: true },
)

function describeSeparator(index: number, reactantCount: number) {
  if (index === 0) {
    return ''
  }
  return index === reactantCount ? '→' : '+'
}
</script>

<template>
  <div class="grid gap-4">
    <label class="field-label">
      {{ translate('Equation') }}
      <input v-model="equationText" class="text-field" autocapitalize="off" />
    </label>
    <p v-if="calculation.status === 'failed'" class="text-sm text-error">
      {{ calculation.message }}
    </p>
    <template v-else>
      <div class="flex flex-wrap items-center gap-2">
        <template v-for="(molecule, index) in calculation.value.molecules" :key="index">
          <span>{{ describeSeparator(index, calculation.value.equation.reactants.length) }}</span>
          <label class="flex items-center gap-1">
            <input
              v-model.number="coefficients[index]"
              type="number"
              min="1"
              class="text-field w-16"
              :aria-label="translate('Number of {formula}', { formula: molecule.formula })"
            />
            <InlineMarkdown :text="`$\\ce{${molecule.formula}}$`" />
          </label>
        </template>
      </div>
      <table class="w-full max-w-form text-left text-sm tabular-nums">
        <thead>
          <tr class="border-b border-border text-muted">
            <th class="py-1">{{ translate('Atoms') }}</th>
            <th>{{ translate('Before') }}</th>
            <th>{{ translate('After') }}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="{ element, before, after } in elementBalances" :key="element">
            <td class="py-1">{{ element }}</td>
            <td>{{ before }}</td>
            <td>{{ after }}</td>
            <td>{{ before === after ? translate('✓ equal') : translate('✗ different') }}</td>
          </tr>
        </tbody>
      </table>
      <p aria-live="polite" :class="isBalanced ? 'text-accent' : 'text-muted'">
        {{
          isBalanced
            ? translate('Balanced!')
            : translate('Change the numbers until every atom is equal.')
        }}
      </p>
      <div>
        <button
          v-if="calculation.value.solution"
          type="button"
          class="button"
          :disabled="isBalanced"
          @click="coefficients = [...calculation.value.solution]"
        >
          {{ translate('Show the answer') }}
        </button>
        <p v-else class="text-muted">
          {{ translate('This equation has no single way to balance it.') }}
        </p>
      </div>
      <p class="flex flex-wrap gap-x-4 text-sm text-muted">
        <span v-for="{ formula, molarMass } in calculation.value.molecules" :key="formula">
          <InlineMarkdown :text="`$\\ce{${formula}}$`" />: {{ formatNumber(molarMass, 5) }} g/mol
        </span>
      </p>
    </template>
  </div>
</template>
