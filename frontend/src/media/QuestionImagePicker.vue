<script setup lang="ts">
import { ref, useTemplateRef } from 'vue'
import { translate } from '../localization/translate'
import { describeError } from '../server/request'
import {
  MAXIMUM_IMAGES,
  findImageFiles,
  readQuestionImage,
  type QuestionImage,
} from './question_images'

defineProps<{ isDisabled: boolean }>()
const images = defineModel<QuestionImage[]>({ required: true })

const problem = ref('')
const fileInput = useTemplateRef('fileInput')

async function addFiles(files: File[]) {
  problem.value = ''
  try {
    const addedImages = await Promise.all(files.map((file) => readQuestionImage(file, file.name)))
    const allImages = [...images.value, ...addedImages]
    images.value = allImages.slice(0, MAXIMUM_IMAGES)
    if (allImages.length > MAXIMUM_IMAGES) {
      problem.value = translate('Add at most 4 images')
    }
  } catch (error) {
    problem.value = describeError(error)
  }
}

async function addChosenFiles() {
  if (fileInput.value) {
    const files = findImageFiles(fileInput.value.files ?? undefined)
    fileInput.value.value = ''
    await addFiles(files)
  }
}

function addPastedFiles(event: ClipboardEvent) {
  const files = findImageFiles(event.clipboardData?.files)
  if (files.length > 0) {
    event.preventDefault()
    void addFiles(files)
  }
}

function remove(id: string) {
  images.value = images.value.filter((image) => image.id !== id)
}

defineExpose({ addPastedFiles })
</script>

<template>
  <div class="flex flex-wrap items-center gap-2">
    <button
      type="button"
      class="icon-button -ml-2 text-sm"
      :title="translate('You can also paste an image')"
      :disabled="isDisabled || images.length >= MAXIMUM_IMAGES"
      @click="fileInput?.click()"
    >
      {{ translate('Add images') }}
    </button>
    <input
      ref="fileInput"
      type="file"
      class="hidden"
      accept="image/*"
      multiple
      :aria-label="translate('Images for your question')"
      @change="addChosenFiles"
    />
    <button
      v-for="image in images"
      :key="image.id"
      type="button"
      class="relative cursor-pointer"
      :title="translate('Remove this image')"
      :aria-label="translate('Remove {name}', { name: image.name })"
      :disabled="isDisabled"
      @click="remove(image.id)"
    >
      <img :src="image.dataUrl" alt="" class="size-12 rounded-control object-cover" />
      <span
        aria-hidden="true"
        class="absolute top-0 right-0 rounded-control bg-surface px-1 text-xs leading-tight"
        >×</span
      >
    </button>
    <p v-if="problem" class="text-sm text-error" role="alert">{{ problem }}</p>
  </div>
</template>
