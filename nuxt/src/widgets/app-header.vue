<template>
    <header class="bg-gray-900/95 text-white border-b border-white/10 backdrop-blur">
        <div class="container mx-auto flex flex-col gap-2 justify-between px-2 py-3 sm:flex-row sm:items-center">
            <NuxtLinkLocale :to="{ name: 'home' }" class="logo text-yellow-400 font-[Montserrat] font-bold text-lg tracking-wide">
                NormWork
            </NuxtLinkLocale>

            <AppNav></AppNav>
        </div>
    </header>
</template>

<script setup>
</script>

<style lang="scss" scoped>
</style>
