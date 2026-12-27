<script setup lang="ts">
import { formatDate, translate } from '../../src/localization/translate'
import { useServerAction } from '../../src/server/server_action'
import ActionFeedback from '../../src/user_interface/ActionFeedback.vue'
import { deleteUser, type ManagedSharedModel, type ManagedUser } from '../administration'
import PasswordResetForm from './PasswordResetForm.vue'
import SharedModelAccessItem from './SharedModelAccessItem.vue'

const props = defineProps<{
  user: ManagedUser
  sharedModels: ManagedSharedModel[]
  reload: () => Promise<void>
}>()

const { state, runAction } = useServerAction()

function confirmDeletion() {
  const { id, email, subject_count: count } = props.user
  const question = translate('Delete {email}?', { email })
  const consequence = translate('Everything they learned is lost. Number of subjects: {count}.', {
    count,
  })
  if (window.confirm(`${question} ${consequence}`)) {
    return runAction(async () => {
      await deleteUser(id)
      await props.reload()
    })
  }
}
</script>

<template>
  <li class="rounded-control border border-border bg-surface">
    <details>
      <summary class="cursor-pointer px-control-x py-control-y wrap-anywhere">
        {{ user.email }}
        <small class="block text-muted">
          {{
            translate('Since {date} · Subjects: {count}', {
              date: formatDate(user.created_at),
              count: user.subject_count,
            })
          }}
        </small>
      </summary>
      <div class="grid gap-4 border-t border-border px-control-x py-4">
        <fieldset v-if="sharedModels.length > 0">
          <legend class="mb-3 font-semibold">{{ translate('Shared language models') }}</legend>
          <ul class="grid gap-3">
            <SharedModelAccessItem
              v-for="model in sharedModels"
              :key="model.id"
              :user="user"
              :model="model"
              :reload="reload"
            />
          </ul>
        </fieldset>
        <div class="flex flex-wrap gap-2">
          <PasswordResetForm :user-id="user.id" />
          <button type="button" class="button" @click="confirmDeletion">
            {{ translate('Delete user') }}
          </button>
        </div>
        <ActionFeedback :state="state" :running-message="translate('One moment…')" />
      </div>
    </details>
  </li>
</template>
