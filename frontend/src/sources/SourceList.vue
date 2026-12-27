<script setup lang="ts">
import { onActivated, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { addSource, loadSources, removeSource, type NewSource, type Source } from './source'
import SourceSearch from './SourceSearch.vue'

const props = defineProps<{ subjectId: string }>()

const { state, runAction } = useServerAction()
const sources = ref<Source[]>([])
const selectedKind = ref<NewSource['kind']>('webpage')
const url = ref('')
const title = ref('')
const content = ref('')

onActivated(() => runAction(reloadSources))

async function reloadSources() {
  sources.value = await loadSources(props.subjectId)
}

function buildSource(): NewSource {
  return selectedKind.value === 'webpage'
    ? { kind: 'webpage', url: url.value }
    : { kind: 'text', title: title.value, content: content.value }
}

function submit() {
  return runAction(async () => {
    await addSource(props.subjectId, buildSource())
    url.value = ''
    title.value = ''
    content.value = ''
    await reloadSources()
  })
}

function remove(sourceId: string) {
  return runAction(async () => {
    await removeSource(props.subjectId, sourceId)
    await reloadSources()
  })
}
</script>

<template>
  <section class="grid gap-5">
    <p class="text-muted">
      {{
        translate('Answers prefer these sources over what the model already knows, and quote them.')
      }}
    </p>
    <ul class="grid gap-2">
      <li
        v-for="source in sources"
        :key="source.id"
        class="flex items-center justify-between gap-3"
      >
        <a
          v-if="source.origin.kind !== 'text'"
          class="text-link"
          :href="source.origin.url"
          target="_blank"
          rel="noreferrer"
        >
          {{ source.title }}
        </a>
        <span v-else>{{ source.title }}</span>
        <small v-if="source.purpose !== 'explanation'" class="ml-auto shrink-0 text-muted">
          {{
            source.purpose === 'practice_test'
              ? translate('Published test')
              : translate('Curriculum')
          }}
        </small>
        <button type="button" class="icon-button" @click="remove(source.id)">
          {{ translate('Remove') }}
        </button>
      </li>
    </ul>
    <SourceSearch :subject-id="subjectId" @found="runAction(reloadSources)" />
    <form class="grid gap-3" @submit.prevent="submit">
      <fieldset class="grid gap-3" :disabled="state.status === 'running'">
        <label class="field-label">
          {{ translate('Add a source') }}
          <select v-model="selectedKind" class="text-field">
            <option value="webpage">{{ translate('Web page') }}</option>
            <option value="text">{{ translate('Text') }}</option>
          </select>
        </label>
        <input
          v-if="selectedKind === 'webpage'"
          v-model="url"
          type="url"
          class="text-field"
          placeholder="https://"
          :aria-label="translate('Address of the page')"
          required
        />
        <template v-else>
          <input
            v-model="title"
            class="text-field"
            :placeholder="translate('Title')"
            :aria-label="translate('Title')"
            required
          />
          <textarea
            v-model="content"
            class="text-field"
            rows="8"
            :placeholder="translate('Paste the text')"
            :aria-label="translate('Text')"
            required
          ></textarea>
        </template>
        <button type="submit" class="primary-button justify-self-start">
          {{ translate('Add') }}
        </button>
      </fieldset>
      <ActionFeedback :state="state" :running-message="translate('Reading…')" />
    </form>
  </section>
</template>
