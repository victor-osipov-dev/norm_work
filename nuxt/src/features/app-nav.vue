<template>
    <div class="app-nav flex items-center gap-4 justify-between">
        <div class="flex gap-2">
            <NuxtLinkLocale :to="{name: 'home'}" class="cursor-pointer">{{ $t('posts') }}</NuxtLinkLocale>
            <NuxtLinkLocale :to="{name: 'orders'}" class="cursor-pointer">{{ $t('orders') }}</NuxtLinkLocale>
        </div>

        

        <div v-if="user" @click="navigateTo(localePath({name: 'profile'}))" class="border border-gray-400 rounded-md px-2 py-1 font-[Montserrat] cursor-pointer" >
            {{ user?.balance ?? 0 }} ₽
        </div>
        <AppButton v-else @click="navigateTo(localePath({name: 'signin'}))" class="cursor-pointer bg-white">{{ $t('signin') }}</AppButton>
    </div>
</template>

<script setup lang="ts">
import type { IUser } from '../entities/user/user_types'
const localePath = useLocalePath()

const { data: user } = useAPI<IUser>('/user/profile', { key: 'user_data' })


useFetch('/api/test', {
    
})
</script>

<style lang="scss" scoped>

</style>