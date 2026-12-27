<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../../localization/translate'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import { attempt } from '../attempt'
import type { SettingsOf } from '../lesson_tool'
import { formatNumber } from '../number'
import { parseFormula, parseKnownValues, solveFormula } from './formula'

const props = defineProps<{ settings: SettingsOf<'formula'> }>()

const givenValues = parseKnownValues(props.settings.known_values)
const formulaText = ref(props.settings.equation)
const enteredValues = ref<Record<string, number | ''>>({ ...givenValues })
const chosenUnknown = ref<string>()

const formula = computed(() =>
  attempt(() => parseFormula(formulaText.value, Object.keys(givenValues))),
)
const variables = computed(() =>
  formula.value.status === 'succeeded' ? formula.value.value.variables : [],
)
const unknownVariable = computed(() =>
  chosenUnknown.value !== undefined && variables.value.includes(chosenUnknown.value)
    ? chosenUnknown.value
    : (variables.value.find((name) => enteredValues.value[name] === undefined) ??
      variables.value[0]),
)
const missingVariables = computed(() =>
  variables.value.filter(
    (name) => name !== unknownVariable.value && typeof enteredValues.value[name] !== 'number',
  ),
)
const solution = computed(() => {
  const unknown = unknownVariable.value
  if (
    formula.value.status === 'failed' ||
    unknown === undefined ||
    missingVariables.value.length > 0
  ) {
    return undefined
  }
  const knownValues = Object.fromEntries(
    variables.value.map((name) => [name, Number(enteredValues.value[name])]),
  )
  return solveFormula(formula.value.value, unknown, knownValues)
})
</script>

<template>
  <div class="grid gap-3">
    <label class="field-label">
      {{ translate('Formula') }}
      <input v-model="formulaText" class="text-field" autocapitalize="off" />
    </label>
    <p v-if="formula.status === 'failed'" class="text-sm text-error">{{ formula.message }}</p>
    <template v-else>
      <InlineMarkdown class="overflow-x-auto text-lg" :text="`$${formula.value.formattedText}$`" />
      <fieldset class="grid gap-2">
        <legend class="mb-2 text-sm text-muted">
          {{ translate('Choose what to calculate, fill in the rest') }}
        </legend>
        <div v-for="name in variables" :key="name" class="flex items-center gap-3">
          <label class="flex min-w-20 cursor-pointer items-center gap-2">
            <input
              type="radio"
              class="accent-accent"
              :checked="name === unknownVariable"
              @change="chosenUnknown = name"
            />
            {{ name }}
          </label>
          <output v-if="name === unknownVariable" class="font-semibold">
            <template v-if="missingVariables.length > 0">
              <span class="font-normal text-muted">{{
                translate('needs {names}', { names: missingVariables.join(', ') })
              }}</span>
            </template>
            <template v-else-if="solution === undefined">{{
              translate('no solution found')
            }}</template>
            <template v-else>= {{ formatNumber(solution) }}</template>
          </output>
          <input
            v-else
            v-model.number="enteredValues[name]"
            type="number"
            step="any"
            class="text-field w-full"
            :aria-label="translate('Value of {name}', { name })"
          />
        </div>
      </fieldset>
    </template>
  </div>
</template>
