<template>
    <Teleport to="body">
        <div
            class="contact-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="contact-modal-title"
            @click.self="emit('close')"
        >
            <div class="contact-modal__panel bg-card border border-line rounded-2xl p-5 sm:p-6 shadow-xl">
                <div class="flex items-start justify-between gap-4 mb-4">
                    <div class="min-w-0">
                        <h2 id="contact-modal-title" class="text-xl font-[Montserrat] font-bold text-theme">Связаться</h2>
                        <p class="mt-1 text-sm text-muted break-words">{{ targetTitle }}</p>
                    </div>
                    <button
                        type="button"
                        class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-red-500 text-white transition-colors hover:bg-red-400 cursor-pointer"
                        aria-label="Закрыть"
                        @click="emit('close')"
                    >
                        <AppIcon size="1rem" name="streamline:delete-1-solid" />
                    </button>
                </div>

                <p v-if="success" class="text-sm text-green-500" role="status">{{ success }}</p>

                <form v-else class="flex flex-col gap-4" @submit.prevent="send">
                    <p v-if="error" class="text-sm text-red-500" role="alert">{{ error }}</p>

                    <AppTextarea
                        ref="messageArea"
                        v-model="message"
                        label="Сообщение"
                        :rows="4"
                    />

                    <div class="flex flex-wrap justify-end gap-3">
                        <AppButton variant="secondary" @click="emit('close')">Отмена</AppButton>
                        <AppButton type="submit" :disabled="pending">{{ pending ? 'Отправка...' : 'Отправить' }}</AppButton>
                    </div>
                </form>

                <div v-if="success" class="mt-4 flex justify-end">
                    <AppButton @click="emit('close')">Закрыть</AppButton>
                </div>
            </div>
        </div>
    </Teleport>
</template>

<script setup lang="ts">
import { getErrorMessage, getErrorStatus } from '~/src/shared/utils/errors'

const props = defineProps<{
    targetType: 'order' | 'post'
    targetId: number
    targetTitle: string
}>()

const emit = defineEmits<{
    (e: 'close'): void
}>()

const { $api } = useNuxtApp()
const localePath = useLocalePath()
const message = ref('')
const error = ref('')
const pending = ref(false)
const success = ref('')
const messageArea = useTemplateRef<{ focus: () => void }>('messageArea')

async function send() {
    const text = message.value.trim()
    if (!text) {
        error.value = 'Введите сообщение'
        return
    }

    error.value = ''
    pending.value = true
    try {
        await $api('/messages', {
            method: 'POST',
            body: {
                target_type: props.targetType,
                target_id: props.targetId,
                message: text,
            },
        })
        success.value = 'Сообщение отправлено. С вами свяжутся.'
        message.value = ''
    } catch (requestError: unknown) {
        if (getErrorStatus(requestError) === 401) {
            await navigateTo(localePath({ name: 'signin' }))
            return
        }
        error.value = getErrorMessage(requestError, 'Не удалось отправить сообщение')
    } finally {
        pending.value = false
    }
}

function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') emit('close')
}

onMounted(() => {
    document.addEventListener('keydown', onKeydown)
    nextTick(() => messageArea.value?.focus())
})

onBeforeUnmount(() => {
    document.removeEventListener('keydown', onKeydown)
})
</script>

<style scoped>
.contact-modal {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1rem;
    background-color: rgba(0, 0, 0, 0.6);
    overflow-y: auto;
}

.contact-modal__panel {
    width: 100%;
    max-width: 28rem;
    max-height: calc(100dvh - 2rem);
    overflow-y: auto;
}
</style>
