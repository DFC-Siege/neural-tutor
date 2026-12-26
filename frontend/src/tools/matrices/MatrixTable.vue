<script setup lang="ts">
import { formatNumber } from '../number'
import type { Matrix } from './matrix'

defineProps<{ matrix: Matrix; isHighlighted: (row: number, column: number) => boolean }>()
</script>

<template>
  <table class="border-x-2 border-content text-center tabular-nums">
    <tbody>
      <tr v-for="(values, row) in matrix" :key="row">
        <td
          v-for="(value, column) in values"
          :key="column"
          class="min-w-10"
          :class="{ 'bg-highlight/30': isHighlighted(row, column) }"
        >
          <slot :row="row" :column="column" :text="formatNumber(value)">
            <span class="block px-2 py-1">{{ formatNumber(value) }}</span>
          </slot>
        </td>
      </tr>
    </tbody>
  </table>
</template>
