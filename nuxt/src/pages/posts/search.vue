<template>
    <AppFilter @search="searchHandle" class="mb-4"></AppFilter>

    <PostList :posts="posts ?? []"></PostList>
</template>

<script setup lang="ts">
import type { IPost } from '~/src/entities/post/post_types';
import type { IFilterPayload } from '~/src/shared/types';

definePageMeta({
    name: 'search-posts'
})

const { $api } = useNuxtApp()
const localePath = useLocalePath()
const route = useRoute()

const query = computed(() => {
    const value = route.query.query
    return typeof value === 'string' ? value : ''
})

const { data: posts } = useAsyncData<IPost[]>(
    'search-posts',
    () => {
        if (!query.value.trim()) {
            return Promise.resolve([])
        }
        return $api<IPost[]>('/posts/search', { query: { query: query.value } })
    },
    { watch: [query] },
)

function searchHandle(payload: IFilterPayload) {
    return navigateTo(localePath({name: 'search-posts', query: { query: payload.query }}))
}
</script>

<style scoped>

</style>
