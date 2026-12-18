<template>
    <div class="container mx-auto px-2 max-w-3xl">
        <h1 class="mb-4 text-2xl sm:text-3xl font-[Montserrat] font-bold text-theme">Контакты</h1>

        <div id="support" class="p-5 sm:p-6 rounded-2xl bg-card border border-line shadow-sm flex flex-col gap-4">
            <p class="text-muted leading-relaxed">
                Есть вопрос по работе сервиса, объявлениям или аккаунту? Напишите нам — сообщение поступит в поддержку NormWork.
            </p>

            <p v-if="success" class="text-sm text-green-500" role="status">{{ success }}</p>

            <form class="flex flex-col gap-4" @submit.prevent="submit">
                <p v-if="error" class="text-sm text-red-500" role="alert">{{ error }}</p>

                <template v-if="!user">
                    <div class="grid gap-4 sm:grid-cols-2">
                        <div class="flex flex-col gap-2">
                            <label for="contact-name" class="text-sm font-medium text-muted">Имя</label>
                            <AppInput
                                id="contact-name"
                                v-model="form.name"
                                autocomplete="name"
                                placeholder="Как к вам обращаться"
                            />
                        </div>
                        <div class="flex flex-col gap-2">
                            <label for="contact-email" class="text-sm font-medium text-muted">Email</label>
                            <AppInput
                                id="contact-email"
                                v-model="form.email"
                                type="email"
                                autocomplete="email"
                                placeholder="you@example.com"
                            />
                        </div>
                    </div>
                </template>
                <p v-else class="text-sm text-muted">
                    Сообщение будет отправлено от имени <span class="text-theme">{{ userName }}</span>.
                </p>

                <AppTextarea
                    v-model="form.message"
                    label="Сообщение"
                    :rows="5"
                />

                <div class="flex justify-end">
                    <AppButton type="submit" :disabled="pending">{{ pending ? 'Отправка...' : 'Отправить' }}</AppButton>
                </div>
            </form>
        </div>
    </div>
</template>

<script setup lang="ts">
import type { IUser } from '~/src/entities/user/user_types'
import { getErrorMessage } from '~/src/shared/utils/errors'

definePageMeta({
    name: 'contacts',
})

usePageSeo({
    title: 'Контакты',
    description: 'Свяжитесь с поддержкой NormWork: вопросы по объявлениям, заказам, аккаунту и работе сервиса.',
})

const { $api } = useNuxtApp()
const { data: user } = useAPI<IUser>('/user/profile', { key: 'user' })

const form = ref({
    name: '',
    email: '',
    message: '',
})
const error = ref('')
const pending = ref(false)
const success = ref('')

const userName = computed(() => {
    const current = user.value
    return current ? `${current.first_name} ${current.last_name}`.trim() : ''
})

async function submit() {
    const message = form.value.message.trim()
    if (!message) {
        error.value = 'Введите сообщение'
        return
    }
    if (!user.value) {
        if (!form.value.name.trim()) {
            error.value = 'Укажите имя'
            return
        }
        if (!form.value.email.trim()) {
            error.value = 'Укажите email'
            return
        }
    }

    error.value = ''
    success.value = ''
    pending.value = true
    try {
        await $api('/messages', {
            method: 'POST',
            body: {
                target_type: 'support',
                message,
                name: form.value.name.trim() || undefined,
                email: form.value.email.trim() || undefined,
            },
        })
        success.value = 'Сообщение отправлено. Мы ответим на указанный email.'
        form.value.message = ''
    } catch (requestError: unknown) {
        error.value = getErrorMessage(requestError, 'Не удалось отправить сообщение')
    } finally {
        pending.value = false
    }
}
</script>
