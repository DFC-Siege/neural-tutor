<script setup lang="ts">
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { saveLanguage, shownChoice } from './language'
import LanguageSelect from './LanguageSelect.vue'
import { translate } from './translate'

const { state, runAction } = useServerAction()
</script>

<template>
  <div class="grid max-w-form gap-3">
    <LanguageSelect
      :is-disabled="state.status === 'running'"
      :language="shownChoice"
      @choose="runAction(() => saveLanguage($event))"
    />
    <small class="text-muted">
      {{
        translate(
          'New lessons are written in this language too. With Automatic, the application follows your browser and lessons follow the language of your question.',
        )
      }}
    </small>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </div>
</template>
