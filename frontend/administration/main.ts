import { createApp } from 'vue'
import { applyAppearance, defaultAppearance } from '../src/appearance/appearance'
import '../src/application/styles.css'
import { applyLanguage, readStoredLanguage } from '../src/localization/language'
import AdministrationShell from './AdministrationShell.vue'
import { router } from './router'

applyAppearance(defaultAppearance)
await applyLanguage(readStoredLanguage()).catch(() => undefined)
createApp(AdministrationShell).use(router).mount('#administration')
