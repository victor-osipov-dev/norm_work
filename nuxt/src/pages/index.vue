<template>
    <div class="container mx-auto px-2 mb-2">
        <section class="py-3 sm:py-5 text-center">
            <h1 class="text-3xl sm:text-4xl font-[Montserrat] font-bold tracking-tight text-theme">
                NormWork <span class="text-yellow-400">—</span> простая фриланс биржа
            </h1>
            <p class="mt-3 text-sm sm:text-base text-muted max-w-2xl mx-auto">
                Найдите исполнителя для задачи или разместите собственное объявление — быстро и без лишних сложностей.
            </p>
        </section>
    </div>

    <CategorySearch></CategorySearch>
    <CategoryList v-for="(posts, category) in posts_by_category" :key="category" :posts="posts" :post_type="category"></CategoryList>
</template>

<script lang="ts" setup>
import type { PostsByCategory } from '../shared/types';

definePageMeta({
    name: 'home'
})
useHead({
    title: 'Главная',
})

const { data: posts_by_category } = useAPI<PostsByCategory>('/posts/by_category', { key: 'posts_by_category' })
</script>

<style lang="scss" scoped>

</style>