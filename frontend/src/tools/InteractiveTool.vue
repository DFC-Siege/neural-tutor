<script setup lang="ts">
import { defineAsyncComponent, type Component } from 'vue'
import type { ToolKind, ToolSettings } from './lesson_tool'

defineProps<{ settings: ToolSettings }>()

const components: Record<ToolKind, Component> = {
  function_plot: defineAsyncComponent(() => import('./expressions/FunctionPlot.vue')),
  formula: defineAsyncComponent(() => import('./expressions/FormulaCalculator.vue')),
  matrix_multiplication: defineAsyncComponent(() => import('./matrices/MatrixMultiplication.vue')),
  chemical_equation: defineAsyncComponent(() => import('./chemistry/EquationBalancer.vue')),
}
</script>

<template>
  <component :is="components[settings.kind]" :settings="settings" />
</template>
