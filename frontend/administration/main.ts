import { createApp } from 'vue'
import '../src/application/styles.css'
import { applyLanguage, readStoredLanguage } from '../src/localization/language'
import AdministrationShell from './AdministrationShell.vue'

await applyLanguage(readStoredLanguage()).catch(() => undefined)
createApp(AdministrationShell).mount('#administration')
