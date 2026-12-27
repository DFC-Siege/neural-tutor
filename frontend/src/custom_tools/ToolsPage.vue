<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import { toolDescriptions, toolNames } from '../tools/lesson_tool'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { addSharedTool, isBeingMade, loadToolOverview, type ToolOverview } from './custom_tool'
import NewToolForm from './NewToolForm.vue'
import OwnToolItem from './OwnToolItem.vue'
import { useProgressCheck } from './progress_check'
import SharedToolItem from './SharedToolItem.vue'

const { state, runAction } = useServerAction()
const overview = ref<ToolOverview>()
const addableTools = computed(
  () =>
    overview.value?.shared_tools.filter(({ id }) => overview.value?.addable_ids.includes(id)) ?? [],
)

onMounted(() => runAction(reloadTools))
useProgressCheck(() => overview.value?.own_tools.some(isBeingMade) ?? false, reloadTools)

async function reloadTools() {
  overview.value = await loadToolOverview()
}

function add(sharedToolId: string) {
  return runAction(async () => {
    await addSharedTool(sharedToolId)
    await reloadTools()
  })
}
</script>

<template>
  <main>
    <div class="page grid gap-10">
      <h1 class="page-title">{{ translate('Tools') }}</h1>
      <ActionFeedback :state="state" :running-message="translate('One moment…')" />
      <template v-if="overview">
        <section class="grid gap-4">
          <h2 class="section-title">{{ translate('Your tools') }}</h2>
          <p class="text-muted">
            {{
              translate(
                'Make a tool here or ask for one in any lesson. An administrator can see the tools made for you, but not your lessons, and can share them with everyone.',
              )
            }}
          </p>
          <NewToolForm :reload-tools="reloadTools" />
          <ul v-if="overview.own_tools.length > 0" class="grid gap-3 sm:grid-cols-2">
            <OwnToolItem
              v-for="ownTool in overview.own_tools"
              :key="ownTool.id"
              :own-tool="ownTool"
              :reload-tools="reloadTools"
            />
          </ul>
          <p v-else>{{ translate('You have no tools yet.') }}</p>
        </section>
        <section class="grid gap-4">
          <h2 class="section-title">{{ translate('Built-in tools') }}</h2>
          <ul class="grid gap-3 sm:grid-cols-2">
            <li v-for="(name, kind) in toolNames" :key="kind" class="tool-item">
              <RouterLink
                class="text-link justify-self-start font-semibold"
                :to="{ name: 'built_in_tool', params: { kind } }"
              >
                {{ translate(name) }}
              </RouterLink>
              <p class="text-sm text-muted">{{ translate(toolDescriptions[kind]) }}</p>
            </li>
          </ul>
        </section>
        <section v-if="addableTools.length > 0" class="grid gap-4">
          <h2 class="section-title">{{ translate('Shared tools') }}</h2>
          <p class="text-muted">
            {{
              translate(
                'Lessons add these to your tools when they use them, unless you removed them before.',
              )
            }}
          </p>
          <ul class="grid gap-3">
            <SharedToolItem v-for="tool in addableTools" :key="tool.id" :tool="tool">
              <button type="button" class="button justify-self-start" @click="add(tool.id)">
                {{ translate('Add to my tools') }}
              </button>
            </SharedToolItem>
          </ul>
        </section>
      </template>
    </div>
  </main>
</template>
