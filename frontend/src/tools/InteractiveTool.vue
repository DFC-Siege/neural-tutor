<script setup lang="ts">
import { defineAsyncComponent, type Component } from 'vue'
import type { LessonToolKind } from './lesson_tool'

defineProps<{ kind: LessonToolKind; inputs: string[] }>()

const components: Record<LessonToolKind, Component> = {
  function_plot: defineAsyncComponent(() => import('./expressions/FunctionPlot.vue')),
  formula: defineAsyncComponent(() => import('./expressions/FormulaCalculator.vue')),
  matrix_multiplication: defineAsyncComponent(() => import('./matrices/MatrixMultiplication.vue')),
  chemical_equation: defineAsyncComponent(() => import('./chemistry/EquationBalancer.vue')),
}
</script>

<template>
  <component :is="components[kind]" :inputs="inputs" />
</template>
