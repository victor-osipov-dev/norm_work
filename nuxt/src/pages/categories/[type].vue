<template>
    <AppFilter class="mb-4" @search="searchHandle" />

    <PostList :posts="posts ?? []" />

    <p v-if="!posts?.length" class="container mx-auto px-2 text-center text-muted">
        В этой категории пока нет объявлений
    </p>
</template>

<script setup lang="ts">
import type { IPost } from '~/src/entities/post/post_types'
import {
    categoryFromSlug,
    serializeCategories,
    type Categories,
    type IFilterPayload,
} from '~/src/shared/types'

definePageMeta({
    name: 'posts',
})

const { $api } = useNuxtApp()
const route = useRoute()
const localePath = useLocalePath()
const { t } = useI18n()

const category = computed<Categories | null>(() => categoryFromSlug(route.params.type))

if (!category.value) {
    throw createError({
        statusCode: 404,
        statusMessage: 'Категория не найдена',
        fatal: true,
    })
}

const { data: posts } = useAsyncData<IPost[]>(
    'category-posts',
    () => $api<IPost[]>('/posts/search', {
        query: {
            query: '',
            category: category.value ?? undefined,
        },
    }),
    { watch: [category] },
)

const seoTitle = computed(() => category.value ? t(category.value) : 'Категория')
const seoDescription = computed(() => category.value
    ? `Объявления в категории «${t(category.value)}» на NormWork: исполнители, цены и отзывы.`
    : 'Объявления на NormWork.')

const { canonical } = usePageSeo({
    title: seoTitle,
    description: seoDescription,
})

useJsonLd(computed<Record<string, unknown>>(() => ({
    '@context': 'https://schema.org',
    '@type': 'CollectionPage',
    name: seoTitle.value,
    description: seoDescription.value,
    url: canonical.value,
    inLanguage: 'ru-RU',
})))

function searchHandle(payload: IFilterPayload) {
    const queryParams: Record<string, string> = {}
    if (payload.query) queryParams.query = payload.query
    if (payload.categories.length) queryParams.category = serializeCategories(payload.categories)
    else if (category.value) queryParams.category = serializeCategories([category.value])

    return navigateTo(localePath({
        name: 'search-posts',
        query: queryParams,
    }))
}
</script>
