<template>
    <div class="container mx-auto ">
        <h1 class="mb-4 text-2xl text-theme">Профиль</h1>
        <div class="p-2 rounded-md bg-card">
            <div class="flex justify-between items-center">
                <div class="flex mb-4 items-center gap-4">
                    <div>
                        <img v-if="user?.avatar" class="rounded-full h-20" :src="user.avatar" alt="">
                        <Icon v-else class="bg-gray-800" name="streamline:user-circle-single-solid" size="5rem" />
                    </div>
                    
                    <div>
                        <p class="text-2xl">{{ user?.first_name ?? 'Имя' }}</p>
                        <p class="text-2xl">{{ user?.last_name ?? 'Фамилия' }}</p>
                    </div>
                </div>
                
                <AppButton v-if="user" @click="logout" class="bg-red-600 max-h-[2rem] text-white">Выйти</AppButton>
            </div>

            <p>Email: {{ user?.email ?? 'Email' }}</p>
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

function logout() {
    navigateTo(localePath({name: 'signin'}))
    clearNuxtData('user')
    $api('/user/logout')
}
</script>