<template>
    <AppFilter class="mb-4" @search="searchHandle" />

    <PostList :posts="posts ?? []" />

    <p v-if="!posts?.length" class="container mx-auto px-2 text-center text-muted">
        {{ emptyText }}
    </p>
</template>

<script setup lang="ts">
import type { IPost } from '~/src/entities/post/post_types'
import {
    normalizeCategories,
    serializeCategories,
    type IFilterPayload,
} from '~/src/shared/types'

definePageMeta({
    name: 'search-posts',
})

const { $api } = useNuxtApp()
const localePath = useLocalePath()
const route = useRoute()
const { t } = useI18n()

const query = computed(() => {
    const value = route.query.query
    return typeof value === 'string' ? value.trim() : ''
})

const categories = computed(() => normalizeCategories(route.query.category))
const categoriesLabel = computed(() => categories.value.map((category) => t(category)).join(', '))

const { data: posts } = useAsyncData<IPost[]>(
    'search-posts',
    () => {
        if (!query.value && !categories.value.length) {
            return Promise.resolve([])
        }

        const params: Record<string, string> = {}
        if (query.value) params.query = query.value
        if (categories.value.length) params.category = serializeCategories(categories.value)

        return $api<IPost[]>('/posts/search', { query: params })
    },
    { watch: [query, categories] },
)

const seoTitle = computed(() => {
    if (query.value) return `Поиск: ${query.value}`
    if (categories.value.length === 1) return `Поиск в категории «${categoriesLabel.value}»`
    if (categories.value.length > 1) return `Поиск в категориях «${categoriesLabel.value}»`
    return 'Поиск объявлений'
})

const seoDescription = computed(() => {
    if (query.value) return `Результаты поиска «${query.value}» среди объявлений исполнителей на NormWork.`
    if (categories.value.length) return `Объявления в категориях «${categoriesLabel.value}» на NormWork: исполнители, цены и отзывы.`
    return 'Поиск объявлений и заказов на фриланс-бирже NormWork.'
})

usePageSeo({
    title: seoTitle,
    description: seoDescription,
})

const emptyText = computed(() => {
    if (!query.value && !categories.value.length) return 'Введите запрос или выберите категорию'
    return 'Ничего не найдено'
})

function searchHandle(payload: IFilterPayload) {
    const queryParams: Record<string, string> = {}
    if (payload.query) queryParams.query = payload.query
    if (payload.categories.length) queryParams.category = serializeCategories(payload.categories)

    return navigateTo(localePath({
        name: 'search-posts',
        query: queryParams,
    }))
}
</script>
