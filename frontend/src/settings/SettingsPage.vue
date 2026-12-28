<script setup lang="ts">
import { translate } from '../localization/translate'
import { logOut } from '../accounts/account'
import AppearanceSettings from '../appearance/AppearanceSettings.vue'
import ToolBuildingSettings from '../custom_tools/ToolBuildingSettings.vue'
import LanguageModelSettings from '../language_models/LanguageModelSettings.vue'
import WebSearchSettings from '../language_models/WebSearchSettings.vue'
import LessonReviewSettings from '../lesson_review/LessonReviewSettings.vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import LanguageSettings from '../localization/LanguageSettings.vue'
import AccessTokenSettings from './AccessTokenSettings.vue'
import PasswordSettings from './PasswordSettings.vue'
import SuggestionSettings from './SuggestionSettings.vue'
import TutorInstructionSettings from './TutorInstructionSettings.vue'

const { state, runAction } = useServerAction()
</script>

<template>
  <main>
    <div class="page grid gap-12">
      <h1 class="page-title">{{ translate('Settings') }}</h1>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Language') }}</h2>
        <LanguageSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Privacy and password') }}</h2>
        <PasswordSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Language models') }}</h2>
        <p class="text-muted">{{ translate('The selected model answers your questions.') }}</p>
        <LanguageModelSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Sources') }}</h2>
        <WebSearchSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Checking lessons') }}</h2>
        <LessonReviewSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Suggested subjects') }}</h2>
        <SuggestionSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('New tools') }}</h2>
        <ToolBuildingSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Tutor instructions') }}</h2>
        <p class="text-muted">
          {{ translate('These instructions are sent along with every question.') }}
        </p>
        <TutorInstructionSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Appearance') }}</h2>
        <AppearanceSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">{{ translate('Other assistants') }}</h2>
        <AccessTokenSettings />
      </section>
      <section class="grid justify-items-start gap-4">
        <h2 class="section-title">{{ translate('Account') }}</h2>
        <button type="button" class="button" @click="runAction(logOut)">
          {{ translate('Log out') }}
        </button>
        <ActionFeedback :state="state" :running-message="translate('One moment…')" />
      </section>
    </div>
  </main>
</template>
