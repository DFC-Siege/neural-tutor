<script setup lang="ts">
import { computed, nextTick, useTemplateRef, watch } from 'vue'
import { translate } from '../../localization/translate'
import ChevronIcon from '../../user_interface/ChevronIcon.vue'
import { questionDrawer, setQuestionDrawer } from './question_drawer'

const isOpen = computed(() => questionDrawer.value === 'open')
const tab = useTemplateRef('tab')
const drawer = useTemplateRef('drawer')

watch(isOpen, async () => {
  const focusedElement = document.activeElement
  const wasInDrawer = drawer.value?.contains(focusedElement)
  const wasOnTab = focusedElement === tab.value
  await nextTick()
  if (wasInDrawer) {
    tab.value?.focus({ preventScroll: true })
  } else if (wasOnTab) {
    drawer.value?.querySelector('button')?.focus({ preventScroll: true })
  }
})
</script>

<template>
  <div
    class="pointer-events-none absolute inset-x-0 bottom-full mx-auto flex max-w-reading origin-bottom justify-end px-content transition-transform duration-180 ease-drawer motion-reduce:transition-none"
    :class="{ 'scale-y-0': isOpen }"
  >
    <button
      ref="tab"
      type="button"
      class="group pointer-events-auto relative -mr-content flex h-5 cursor-pointer text-muted outline-none after:absolute after:right-0 after:-left-1 after:-top-3 after:-bottom-3 hover:text-accent"
      :aria-label="translate('Your question')"
      :aria-expanded="isOpen"
      aria-controls="question-drawer"
      :inert="isOpen"
      @click="setQuestionDrawer('open')"
    >
      <svg viewBox="0 0 84 20" class="h-5 w-21 overflow-visible" aria-hidden="true">
        <path class="fill-surface" d="M0 20C16 20 16 .5 32 .5H52C68 .5 68 20 84 20Z" />
        <path
          class="fill-none stroke-border group-focus-visible:stroke-accent group-focus-visible:stroke-2"
          d="M0 19.5C16 19.5 16 .5 32 .5H52C68 .5 68 19.5 84 19.5"
        />
      </svg>
      <ChevronIcon class="absolute inset-x-0 top-1.5 mx-auto rotate-180" />
    </button>
  </div>
  <div
    id="question-drawer"
    ref="drawer"
    class="grid transition-[grid-template-rows] duration-180 ease-drawer motion-reduce:transition-none"
    :class="isOpen ? 'grid-rows-[1fr]' : 'grid-rows-[0fr]'"
    :inert="!isOpen"
  >
    <div class="min-h-bar-y min-w-0 overflow-hidden">
      <div class="mx-auto max-w-reading px-content py-bar-y">
        <slot></slot>
      </div>
    </div>
  </div>
</template>
