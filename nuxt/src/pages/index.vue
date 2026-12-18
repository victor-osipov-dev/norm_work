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

    <CategorySearch />
    <CategoryList v-for="(posts, category) in postsByCategory" :key="category" :posts="posts" :post_type="category" />
</template>

<script lang="ts" setup>
import type { PostsByCategory } from '../shared/types'

definePageMeta({
    name: 'home',
})

const description = 'Найдите исполнителя для задачи или разместите собственное объявление — быстро и без лишних сложностей.'
const { canonical, siteUrl } = usePageSeo({
    title: 'Простая фриланс биржа',
    description,
})

useJsonLd({
    '@context': 'https://schema.org',
    '@type': 'WebSite',
    name: 'NormWork',
    url: canonical.value,
    description,
    inLanguage: 'ru-RU',
    potentialAction: {
        '@type': 'SearchAction',
        target: `${siteUrl}/posts/search?query={search_term_string}`,
        'query-input': 'required name=search_term_string',
    },
})

const { data: postsByCategory } = useAPI<PostsByCategory>('/posts/by_category', { key: 'posts_by_category' })
</script>
