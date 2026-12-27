<script setup lang="ts">
import { logOut } from '../accounts/account'
import AppearanceSettings from '../appearance/AppearanceSettings.vue'
import ToolBuildingSettings from '../custom_tools/ToolBuildingSettings.vue'
import LanguageModelSettings from '../language_models/LanguageModelSettings.vue'
import WebSearchSettings from '../language_models/WebSearchSettings.vue'
import LessonReviewSettings from '../lesson_review/LessonReviewSettings.vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import AccessTokenSettings from './AccessTokenSettings.vue'
import TutorInstructionSettings from './TutorInstructionSettings.vue'

const { state, runAction } = useServerAction()
</script>

<template>
  <main>
    <div class="page grid gap-12">
      <h1 class="page-title">Settings</h1>
      <section class="grid gap-4">
        <h2 class="section-title">Language models</h2>
        <p class="text-muted">The selected model answers your questions.</p>
        <LanguageModelSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">Sources</h2>
        <WebSearchSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">Checking lessons</h2>
        <LessonReviewSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">New tools</h2>
        <ToolBuildingSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">Tutor instructions</h2>
        <p class="text-muted">These instructions are sent along with every question.</p>
        <TutorInstructionSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">Appearance</h2>
        <AppearanceSettings />
      </section>
      <section class="grid gap-4">
        <h2 class="section-title">Other assistants</h2>
        <AccessTokenSettings />
      </section>
      <section class="grid justify-items-start gap-4">
        <h2 class="section-title">Account</h2>
        <button type="button" class="button" @click="runAction(logOut)">Log out</button>
        <ActionFeedback :state="state" running-message="One moment…" />
      </section>
    </div>
  </main>
</template>
