<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue'
import type { UsableTool } from './custom_tool'
import { createFrameDocument, parseFrameMessage, readTheme } from './tool_frame'
import { readProgress, saveProgress, type ProgressPlace } from './progress/saved_progress'
import { forgetStart, hasUnfinishedStart, rememberStart } from './unfinished_start'

const props = defineProps<{
  startId: string
  tool: Pick<UsableTool, 'name' | 'code' | 'inputs'>
  progressPlace?: ProgressPlace | undefined
}>()
const emit = defineEmits<{ crash: [message: string] }>()

const startLimitInMilliseconds = 10_000

const frame = useTemplateRef('frame')
const frameDocument = ref<string>()
const height = ref(0)
const { startId } = props
let startTimer: number | undefined

const visibilityObserver = new IntersectionObserver((entries) => {
  if (entries.some(({ isIntersecting }) => isIntersecting)) {
    visibilityObserver.disconnect()
    start()
  }
})

onMounted(() => {
  window.addEventListener('message', receiveMessage)
  window.addEventListener('pagehide', finishStart)
  if (frame.value) {
    visibilityObserver.observe(frame.value)
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('message', receiveMessage)
  window.removeEventListener('pagehide', finishStart)
  finishStart()
  visibilityObserver.disconnect()
})

function start() {
  if (hasUnfinishedStart(startId)) {
    crash('The code never finished and froze the page')
    return
  }
  rememberStart(startId)
  frameDocument.value = createFrameDocument(
    props.tool.code,
    props.tool.inputs,
    readTheme(),
    props.progressPlace ? readProgress(props.progressPlace) : null,
  )
  startTimer = window.setTimeout(
    () => crash('The code did not finish within ten seconds'),
    startLimitInMilliseconds,
  )
}

function finishStart() {
  window.clearTimeout(startTimer)
  forgetStart(startId)
}

function crash(message: string) {
  finishStart()
  emit('crash', message)
}

function receiveMessage({ source, data }: MessageEvent) {
  if (!frame.value || source !== frame.value.contentWindow) {
    return
  }
  const message = parseFrameMessage(data)
  switch (message?.kind) {
    case 'started':
      return finishStart()
    case 'resized':
      height.value = message.height
      return
    case 'progressed':
      if (props.progressPlace) {
        saveProgress(props.progressPlace, message.progress)
      }
      return
    case 'crashed':
      crash(message.message)
  }
}
</script>

<template>
  <iframe
    ref="frame"
    class="min-h-8 w-full"
    sandbox="allow-scripts"
    referrerpolicy="no-referrer"
    :title="tool.name"
    :srcdoc="frameDocument"
    :style="{ height: `${height}px` }"
  ></iframe>
</template>
