<template>
    <div class="flex-grow grid place-items-center px-4 py-6">
        <form class="w-full max-w-md bg-card border border-line p-6 sm:p-8 rounded-2xl shadow-sm" @submit.prevent="signin">
            <h1 class="text-3xl font-[Montserrat] font-bold mb-6 text-center text-theme">Войти</h1>

            <p v-if="error" class="mb-4 text-sm text-red-500" role="alert">{{ error }}</p>

            <div class="flex gap-4 flex-col xs:flex-row mb-4">
                <AppInput v-model="form.email" type="email" autocomplete="email" aria-label="Email" placeholder="Email" class="flex-grow" />
                <AppInput v-model="form.password" type="password" autocomplete="current-password" aria-label="Пароль" placeholder="Пароль" class="flex-grow" />
            </div>

            <NuxtLinkLocale class="text-sm text-muted hover:text-theme transition-colors hover:underline block mb-6 w-max" :to="{ name: 'signup' }">Регистрация</NuxtLinkLocale>

            <div class="flex flex-col-reverse xs:flex-row gap-4 justify-between xs:items-center">
                <div class="flex gap-3">
                    <a class="bg-white border border-line px-4 py-1.5 rounded-lg flex-grow xs:flex-grow-0 flex justify-center transition-colors hover:bg-gray-100"
                        :href="`${apiBase}/auth/google/redirect`" aria-label="Войти через Google"><img class="h-8"
                            src="@/shared/img/google.webp" alt=""></a>

                    <a class="bg-white border border-line px-4 py-1.5 rounded-lg flex-grow xs:flex-grow-0 flex justify-center transition-colors hover:bg-gray-100"
                        :href="`${apiBase}/auth/yandex/redirect`" aria-label="Войти через Яндекс"><img class="h-8"
                            src="@/shared/img/yandex.png" alt=""></a>
                </div>

                <AppButton type="submit" :disabled="pending">{{ pending ? 'Вход...' : 'Войти' }}</AppButton>
            </div>
        </form>
    </div>
</template>

<script setup lang="ts">
import { getErrorMessage } from '~/src/shared/utils/errors'

definePageMeta({
    name: 'signin',
})

usePageSeo({
    title: 'Вход',
    description: 'Войдите в личный кабинет NormWork, чтобы размещать объявления, откликаться на заказы и управлять избранным.',
    noindex: true,
})

const { $api } = useNuxtApp()
const route = useRoute()
const localePath = useLocalePath()
const config = useRuntimeConfig()
const apiBase = config.public.apiBase

const form = ref({
    email: '',
    password: '',
})
const error = ref('')
const pending = ref(false)

if (typeof route.query.oauth_error === 'string') {
    error.value = route.query.oauth_error
}

async function signin() {
    error.value = ''
    pending.value = true
    try {
        await $api('/auth/signin', {
            body: form.value,
            method: 'POST',
        })
        clearNuxtData('user')
        await navigateTo(localePath({ name: 'profile' }))
    } catch (requestError: unknown) {
        error.value = getErrorMessage(requestError, 'Не удалось войти')
    } finally {
        pending.value = false
    }
}
</script>
