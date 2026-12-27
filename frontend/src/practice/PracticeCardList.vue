<script setup lang="ts">
import { translate } from '../localization/translate'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import { useServerAction } from '../server/server_action'
import SpeakButton from '../speech/SpeakButton.vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { deleteCard, findSpokenFront, type PracticeCard } from './practice_card'

defineProps<{ cards: PracticeCard[] }>()

const { state, runAction } = useServerAction()
</script>

<template>
  <div class="grid gap-3">
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <ul class="grid gap-4">
      <li v-for="card in cards" :key="card.id" class="flex items-start gap-3">
        <SpeakButton
          v-if="card.language_code"
          :text="findSpokenFront(card)"
          :language-code="card.language_code"
        />
        <div class="min-w-0 flex-1 wrap-anywhere">
          <strong :lang="card.language_code ?? undefined"
            ><InlineMarkdown :text="card.front"
          /></strong>
          · <InlineMarkdown :text="card.back" />
          <p class="text-sm text-muted">
            <span :lang="card.language_code ?? undefined">{{ card.example }}</span>
            <SpeakButton
              v-if="card.language_code && card.example"
              :text="card.example"
              :language-code="card.language_code"
            />
            {{ card.example_translation }}
          </p>
        </div>
        <small class="py-1 text-muted">{{ translate(masteryDescriptions[card.level]) }}</small>
        <button type="button" class="icon-button" @click="runAction(() => deleteCard(card.id))">
          {{ translate('Remove') }}
        </button>
      </li>
    </ul>
  </div>
</template>
