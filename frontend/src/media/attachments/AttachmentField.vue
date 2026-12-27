<script setup lang="ts">
import { computed, ref, useTemplateRef, watch } from 'vue'
import { translate } from '../../localization/translate'
import { describeError } from '../../server/request'
import { limitAttachments, readAttachments, type QuestionAttachment } from './attachment'

const props = defineProps<{ isDisabled: boolean; acceptsFiles: boolean }>()
const attachments = defineModel<QuestionAttachment[]>({ required: true })
const isReading = defineModel<boolean>('isReading', { required: true })

const problem = ref('')
const waitingFiles: File[] = []
const canAdd = computed(() => props.acceptsFiles && !props.isDisabled)
const fileInput = useTemplateRef('fileInput')

watch(attachments, (current) => {
  if (current.length === 0) {
    problem.value = ''
  }
})

async function addFiles(files: File[]) {
  waitingFiles.push(...files)
  if (isReading.value) {
    return
  }
  problem.value = ''
  isReading.value = true
  for (let file = waitingFiles.shift(); file !== undefined; file = waitingFiles.shift()) {
    await addFile(file)
  }
  isReading.value = false
}

async function addFile(file: File) {
  try {
    const added = await readAttachments(file)
    const selection = limitAttachments([...attachments.value, ...added.attachments])
    attachments.value = selection.attachments
    problem.value = selection.problem || added.problem || problem.value
  } catch (error) {
    problem.value = `${file.name}: ${describeError(error)}`
  }
}

async function addChosenFiles() {
  if (fileInput.value) {
    const files = [...(fileInput.value.files ?? [])]
    fileInput.value.value = ''
    await addFiles(files)
  }
}

function addPastedFiles(event: ClipboardEvent) {
  const files = [...(event.clipboardData?.files ?? [])]
  const hasText = event.clipboardData?.types.includes('text/plain')
  if (files.length > 0 && !hasText && canAdd.value) {
    event.preventDefault()
    void addFiles(files)
  }
}

function allowDrop(event: DragEvent) {
  if (event.dataTransfer?.types.includes('Files')) {
    event.preventDefault()
    event.dataTransfer.dropEffect = canAdd.value ? 'copy' : 'none'
  }
}

function addDroppedFiles(event: DragEvent) {
  const files = [...(event.dataTransfer?.files ?? [])]
  if (files.length > 0) {
    event.preventDefault()
    if (canAdd.value) {
      void addFiles(files)
    }
  }
}

function remove(id: string) {
  attachments.value = attachments.value.filter((attachment) => attachment.id !== id)
}
</script>

<template>
  <div
    class="attachment-field"
    @paste="addPastedFiles"
    @dragover="allowDrop"
    @drop="addDroppedFiles"
  >
    <ul v-if="acceptsFiles && attachments.length > 0" class="flex flex-wrap gap-2 px-2 pt-2">
      <li v-for="{ id, name, content } in attachments" :key="id" class="attachment-chip">
        <img
          v-if="content.kind === 'image'"
          :src="content.dataUrl"
          alt=""
          class="size-8 rounded-xs object-cover"
        />
        <span class="truncate">{{ name }}</span>
        <button
          type="button"
          class="icon-button"
          :aria-label="translate('Remove {name}', { name })"
          :disabled="isDisabled"
          @click="remove(id)"
        >
          ×
        </button>
      </li>
    </ul>
    <p v-if="isReading" class="px-control-x pt-2 text-sm text-muted" role="status">
      {{ translate('Reading…') }}
    </p>
    <p v-if="acceptsFiles && problem" class="px-control-x pt-2 text-sm text-error" role="alert">
      {{ problem }}
    </p>
    <div class="flex min-w-0 items-end">
      <button
        v-if="acceptsFiles"
        type="button"
        class="icon-button grid h-control-content place-items-center px-3 text-xl leading-none"
        :title="translate('Add images or files. You can also paste or drop them')"
        :aria-label="translate('Add images or files')"
        :disabled="isDisabled"
        @click="fileInput?.click()"
      >
        +
      </button>
      <slot></slot>
    </div>
    <input
      ref="fileInput"
      type="file"
      class="hidden"
      multiple
      :aria-label="translate('Images and files for your question')"
      @change="addChosenFiles"
    />
  </div>
</template>
