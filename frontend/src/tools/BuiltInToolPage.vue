<script setup lang="ts">
import { translate } from '../localization/translate'
import InteractiveTool from './InteractiveTool.vue'
import { exampleSettings, toolNames, type ToolKind } from './lesson_tool'

defineProps<{ kind: ToolKind }>()
</script>

<template>
  <main>
    <div class="page grid min-w-0 grid-cols-1 gap-4">
      <RouterLink class="text-link justify-self-start text-sm" :to="{ name: 'tools' }">
        {{ translate('← All tools') }}
      </RouterLink>
      <h1 class="page-title">{{ translate(toolNames[kind]) }}</h1>
      <InteractiveTool :settings="exampleSettings[kind]" />
    </div>
  </main>
</template>
