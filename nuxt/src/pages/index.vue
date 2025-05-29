<template>
    <div class="container mx-auto mb-4">
        <h1 class="text-3xl text-center text-theme">NormWork - простая фриланс биржа</h1>
    </div>
    
    <CategorySearch></CategorySearch>
    <CategoryList v-for="(posts, category) in posts_by_category" :posts="posts" :post_type="category"></CategoryList>
</template>

<script lang="ts" setup>
import type { PostsByCategory } from '../shared/types';

definePageMeta({
    name: 'home'
})
useHead({
    title: 'Главная',
})

const { data: posts_by_category } = useFetch<PostsByCategory>('http://localhost:8000/posts/by_category', { server: true, key: 'posts_by_category' })
const posts_by_category2 = useNuxtData('posts_by_category')
console.log('posts_by_category', posts_by_category2.data.value == posts_by_category.value);

</script>

<style lang="scss" scoped>

</style>