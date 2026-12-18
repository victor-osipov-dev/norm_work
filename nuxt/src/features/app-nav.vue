<template>
    <div class="app-nav flex flex-wrap items-center gap-4 justify-between">
        <div class="flex flex-wrap items-center gap-4 sm:gap-6">
            <NuxtLinkLocale :to="{ name: 'home' }" class="cursor-pointer text-sm font-medium text-gray-200 transition-colors hover:text-yellow-400">
                {{ $t('posts') }}
            </NuxtLinkLocale>
            <NuxtLinkLocale :to="{ name: 'orders' }" class="cursor-pointer text-sm font-medium text-gray-200 transition-colors hover:text-yellow-400">
                {{ $t('orders') }}
            </NuxtLinkLocale>
            <NuxtLinkLocale :to="{ name: 'create-post' }" class="cursor-pointer text-sm font-medium text-gray-200 transition-colors hover:text-yellow-400">
                {{ $t('createPost') }}
            </NuxtLinkLocale>
        </div>

        <NuxtLinkLocale
            v-if="user"
            :to="{ name: 'profile' }"
            class="border border-white/20 rounded-lg px-3 py-1.5 text-sm font-[Montserrat] cursor-pointer transition-colors hover:border-yellow-400 hover:text-yellow-400"
        >
            {{ user.balance ?? 0 }} ₽
        </NuxtLinkLocale>
        <AppButton v-else variant="light" @click="navigateTo(localePath({ name: 'signin' }))">{{ $t('signin') }}</AppButton>
    </div>
</template>

<script setup lang="ts">
import type { IUser } from '../entities/user/user_types'

const localePath = useLocalePath()
const { data: user } = useAPI<IUser>('/user/profile', { key: 'user' })
</script>
