<script setup lang="ts">
import { formatDate, translate } from '../../src/localization/translate'
import { useServerAction } from '../../src/server/server_action'
import ActionFeedback from '../../src/user_interface/ActionFeedback.vue'
import {
  allowSharedModel,
  deleteUser,
  refuseSharedModel,
  type ManagedUser,
} from '../administration'
import PasswordResetForm from './PasswordResetForm.vue'

const props = defineProps<{ user: ManagedUser; reload: () => Promise<void> }>()

const { state, runAction } = useServerAction()

function toggleSharedModel() {
  return runAction(async () => {
    const changeAccess = props.user.may_use_shared_model ? refuseSharedModel : allowSharedModel
    await changeAccess(props.user.id)
    await props.reload()
  })
}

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
          <template v-if="user.may_use_shared_model">
            ·
            {{
              translate('Shared model: {count} requests this month', {
                count: user.shared_request_count,
              })
            }}
          </template>
        </small>
      </summary>
      <div class="grid gap-4 border-t border-border px-control-x py-4">
        <label class="flex cursor-pointer items-center gap-3">
          <input
            type="checkbox"
            class="accent-accent"
            :checked="user.may_use_shared_model"
            :disabled="state.status === 'running'"
            @click.prevent="toggleSharedModel"
          />
          {{ translate('May use the shared language model') }}
        </label>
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
