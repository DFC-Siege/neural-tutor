import { createApp } from 'vue'
import { appearance, applyAppearance } from './appearance/appearance'
import ApplicationShell from './application/ApplicationShell.vue'
import { router } from './application/router'
import './application/styles.css'
import { applyLanguage, readStoredLanguage } from './localization/language'

applyAppearance(appearance.value)
await applyLanguage(readStoredLanguage()).catch(() => undefined)
createApp(ApplicationShell).use(router).mount('#application')
