<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { translate } from '../localization/translate'
import { describeQuestion } from '../learning/inquiries/inquiry'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  isBeingMade,
  loadToolOverview,
  loadUsesOfTool,
  type CustomToolUse,
  type OwnTool,
} from './custom_tool'
import CustomToolCard from './CustomToolCard.vue'
import FailedChange from './FailedChange.vue'
import { findLastUse } from './progress/last_use'
import { useProgressCheck } from './progress_check'
import ToolExample from './ToolExample.vue'
import ToolOffer from './ToolOffer.vue'

const props = defineProps<{ toolId: string }>()

const exampleChoice = 'example'

const router = useRouter()
const { state, runAction } = useServerAction()
const ownTool = ref<OwnTool>()
const toolUses = ref<CustomToolUse[]>([])
const choice = ref(exampleChoice)
const selectedUse = computed(() => toolUses.value.find(({ id }) => id === choice.value))
const title = computed(() => {
  const tool = ownTool.value?.tool
  return tool?.status === 'usable' ? tool.name : translate('Tool')
})

onMounted(() =>
  runAction(async () => {
    await reloadTool()
    choice.value = findLastUse(toolUses.value)?.id ?? exampleChoice
  }),
)
useProgressCheck(() => ownTool.value !== undefined && isBeingMade(ownTool.value), reloadTool)

async function reloadTool() {
  const [overview, loadedUses] = await Promise.all([
    loadToolOverview(),
    loadUsesOfTool(props.toolId),
  ])
  ownTool.value = overview.own_tools.find(({ id }) => id === props.toolId)
  toolUses.value = loadedUses
  if (ownTool.value === undefined) {
    await router.replace({ name: 'tools' })
  }
}
</script>

<template>
  <main>
    <div class="page grid min-w-0 grid-cols-1 gap-4">
      <RouterLink class="text-link justify-self-start text-sm" :to="{ name: 'tools' }">
        {{ translate('← All tools') }}
      </RouterLink>
      <h1 class="page-title wrap-anywhere">{{ title }}</h1>
      <ActionFeedback :state="state" :running-message="translate('One moment…')" />
      <template v-if="ownTool && state.status !== 'running'">
        <label v-if="toolUses.length > 0" class="field-label">
          {{ translate('Use it with') }}
          <select v-model="choice" class="text-field">
            <option v-for="toolUse in toolUses" :key="toolUse.id" :value="toolUse.id">
              {{ toolUse.subject_title }} · {{ describeQuestion(toolUse.question) }}
            </option>
            <option :value="exampleChoice">{{ translate('An example') }}</option>
          </select>
        </label>
        <FailedChange :own-tool="ownTool" />
        <CustomToolCard
          v-if="selectedUse"
          :key="selectedUse.id"
          :tool-use="selectedUse"
          :reload-tools="reloadTool"
        />
        <ToolExample v-else :own-tool="ownTool" :reload-tools="reloadTool" />
        <ToolOffer :own-tool="ownTool" :reload-tools="reloadTool" />
      </template>
    </div>
  </main>
</template>
