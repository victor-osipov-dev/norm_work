<template>
    <div class="container mx-auto px-2">
        <h1 class="mb-4 text-2xl font-[Montserrat] font-bold text-theme">Профиль</h1>
        <div class="p-5 sm:p-6 rounded-2xl bg-card border border-line shadow-sm">
            <div class="flex flex-wrap gap-4 justify-between items-center">
                <div class="flex mb-2 items-center gap-4">
                    <div>
                        <img v-if="user?.avatar" class="rounded-full h-20 w-20 object-cover" :src="user.avatar" alt="">
                        <Icon v-else class="text-gray-400 rounded-full" name="streamline:user-circle-single-solid" size="5rem" />
                    </div>

                    <div>
                        <p class="text-2xl font-[Montserrat] font-semibold">{{ user?.first_name ?? 'Имя' }}</p>
                        <p class="text-2xl font-[Montserrat] font-semibold">{{ user?.last_name ?? 'Фамилия' }}</p>
                    </div>
                </div>

                <AppButton v-if="user" variant="danger" @click="logout">Выйти</AppButton>
            </div>

            <p class="text-muted">Email: <span class="text-theme">{{ user?.email ?? 'Email' }}</span></p>
        </div>
    </div>
</template>


<script setup lang="ts">
import type { IUser } from '../entities/user/user_types';

definePageMeta({
    name: 'profile'
})

const { $api } = useNuxtApp()
const localePath = useLocalePath()

const { data: user } = useAPI<IUser>('/user/profile', { key: 'user' })

async function logout() {
    try {
        await $api('/auth/logout', { method: 'POST' })
    } finally {
        clearNuxtData('user')
        await navigateTo(localePath({name: 'signin'}))
    }
}
</script>