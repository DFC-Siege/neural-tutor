<script setup lang="ts">
import { ref } from 'vue'
import type { SharedTool } from './custom_tool'
import ToolPreview from './ToolPreview.vue'

defineProps<{ tool: SharedTool; previewId?: string }>()

const isOpen = ref(false)
</script>

<template>
  <li class="grid min-w-0 grid-cols-1 gap-3 rounded-control border border-border bg-surface p-4">
    <button
      type="button"
      class="cursor-pointer text-left font-semibold wrap-anywhere"
      :aria-expanded="isOpen"
      @click="isOpen = !isOpen"
    >
      <span aria-hidden="true" class="mr-2 text-sm text-muted">{{ isOpen ? '▾' : '▸' }}</span>
      {{ tool.name }}
    </button>
    <p class="text-sm text-muted">{{ tool.description }}</p>
    <ToolPreview v-if="isOpen" :key="tool.code" :preview-id="previewId ?? tool.id" :tool="tool" />
    <slot></slot>
  </li>
</template>
