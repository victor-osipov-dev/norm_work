<template>
    <div class="container mx-auto px-4 flex-grow grid place-items-center py-6">
        <form class="w-full max-w-md bg-card border border-line p-6 sm:p-8 rounded-2xl shadow-sm" @submit.prevent="register">
            <h1 class="text-3xl font-[Montserrat] font-bold mb-6 text-center text-theme">Регистрация</h1>

            <p v-if="error" class="mb-4 text-sm text-red-500" role="alert">{{ error }}</p>

            <div class="grid gap-4 mb-6 xs:grid-cols-2">
                <AppInput v-model="form.first_name" autocomplete="given-name" aria-label="Имя" placeholder="Имя" />
                <AppInput v-model="form.last_name" autocomplete="family-name" aria-label="Фамилия" placeholder="Фамилия" />

                <hr class="border-line xs:hidden">

                <AppInput v-model="form.email" type="email" autocomplete="email" aria-label="Email" placeholder="Email" />
                <AppInput v-model="form.password" type="password" autocomplete="new-password" aria-label="Пароль" placeholder="Пароль (мин. 8 символов)" />
            </div>

            <div class="flex flex-wrap gap-4 justify-between items-center">
                <NuxtLinkLocale class="text-sm text-muted hover:text-theme transition-colors hover:underline" :to="{ name: 'signin' }">Войти</NuxtLinkLocale>

                <AppButton type="submit" :disabled="pending">{{ pending ? 'Регистрация...' : 'Зарегистрироваться' }}</AppButton>
            </div>
        </form>
    </div>
</template>

<script setup lang="ts">
import { getErrorMessage } from '~/src/shared/utils/errors'

definePageMeta({
    name: 'signup',
})

usePageSeo({
    title: 'Регистрация',
    description: 'Создайте аккаунт на NormWork, чтобы размещать объявления, откликаться на заказы и общаться с исполнителями.',
    noindex: true,
})

const { $api } = useNuxtApp()
const localePath = useLocalePath()

const form = ref({
    first_name: '',
    last_name: '',
    email: '',
    password: '',
})
const error = ref('')
const pending = ref(false)

async function register() {
    error.value = ''
    pending.value = true
    try {
        await $api('/user/register', { body: form.value, method: 'POST' })
        clearNuxtData('user')
        await navigateTo(localePath({ name: 'profile' }))
    } catch (requestError: unknown) {
        error.value = getErrorMessage(requestError, 'Не удалось зарегистрироваться')
    } finally {
        pending.value = false
    }
}
</script>
