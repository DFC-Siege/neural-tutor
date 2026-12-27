<script setup lang="ts">
import { applyLanguage, shownChoice } from '../src/localization/language'
import LanguageSelect from '../src/localization/LanguageSelect.vue'
import { translate } from '../src/localization/translate'
import { useServerAction } from '../src/server/server_action'
import ActionFeedback from '../src/user_interface/ActionFeedback.vue'
import AdministratorSection from './AdministratorSection.vue'
import RegistrationSection from './RegistrationSection.vue'

const { state, runAction } = useServerAction()
</script>

<template>
  <div class="grid gap-12">
    <h1 class="page-title">{{ translate('Settings') }}</h1>
    <RegistrationSection />
    <AdministratorSection />
    <section class="grid gap-3">
      <LanguageSelect
        class="max-w-form"
        :language="shownChoice"
        :is-disabled="state.status === 'running'"
        @choose="runAction(() => applyLanguage($event))"
      />
      <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    </section>
  </div>
</template>
