import { ref } from 'vue'
import { createDelayedSaving } from '../../server/delayed_saving'

export const cloudSettingNames = [
  'space',
  'pullBetweenRelated',
  'movement',
  'pushBetweenGroups',
  'pushBetweenUnrelated',
  'holdGroupsTogether',
] as const

export type CloudSettingName = (typeof cloudSettingNames)[number]

export type CloudSettings = Record<CloudSettingName, number>

export const defaultCloudSettings: CloudSettings = {
  space: 50,
  pullBetweenRelated: 50,
  movement: 50,
  pushBetweenGroups: 50,
  pushBetweenUnrelated: 50,
  holdGroupsTogether: 50,
}

export const cloudSettings = ref<CloudSettings>({ ...defaultCloudSettings })

export const cloudSettingsSaving = createDelayedSaving(
  '/account/cloud-settings',
  () => cloudSettings.value,
)

export function showAccountCloudSettings(accountSettings: CloudSettings | null) {
  cloudSettings.value = { ...defaultCloudSettings, ...accountSettings }
}

export function changeCloudSettings(settings: CloudSettings) {
  cloudSettings.value = settings
  cloudSettingsSaving.schedule()
}
