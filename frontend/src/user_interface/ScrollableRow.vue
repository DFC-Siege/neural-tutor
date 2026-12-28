<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue'

const row = useTemplateRef('row')
const content = useTemplateRef('content')
const isCutOffAtStart = ref(false)
const isCutOffAtEnd = ref(false)
const resizeObserver = new ResizeObserver(measure)

onMounted(() => {
  for (const element of [row.value, content.value]) {
    if (element) {
      resizeObserver.observe(element)
    }
  }
})

onBeforeUnmount(() => resizeObserver.disconnect())

function measure() {
  if (row.value) {
    const { scrollLeft, scrollWidth, clientWidth } = row.value
    isCutOffAtStart.value = scrollLeft >= 1
    isCutOffAtEnd.value = scrollWidth - clientWidth - scrollLeft >= 1
  }
}
</script>

<template>
  <div
    ref="row"
    class="scrollable-row"
    :class="{ 'fade-start': isCutOffAtStart, 'fade-end': isCutOffAtEnd }"
    @scroll.passive="measure"
  >
    <div ref="content" class="w-max">
      <slot></slot>
    </div>
  </div>
</template>

<style scoped>
.scrollable-row {
  --start-fade: 0rem;
  --end-fade: 0rem;
  overflow-x: auto;
  scrollbar-width: none;
  mask-image: linear-gradient(
    to right,
    transparent,
    black var(--start-fade),
    black calc(100% - var(--end-fade)),
    transparent
  );
}

.fade-start {
  --start-fade: 2.5rem;
}

.fade-end {
  --end-fade: 2.5rem;
}
</style>
