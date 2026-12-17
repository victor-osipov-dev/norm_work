<template>
    <section class="container mx-auto px-2">
        <div class="bg-card border border-line rounded-2xl p-4 sm:p-5 shadow-sm flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
            <ul class="category-list flex flex-wrap gap-2 order-2 lg:order-1">
                <li v-for="category in categories" :key="category.key">
                    <a
                        :href="`#${category.key}`"
                        class="inline-flex items-center rounded-full border border-line bg-surface-2 px-4 py-2 text-sm font-medium text-theme transition-colors hover:border-yellow-400 hover:bg-yellow-400/10"
                    >
                        {{ $t(category.key) }}
                    </a>
                </li>
            </ul>

            <form @submit.prevent="searchPosts" class="flex w-full lg:w-auto lg:min-w-[22rem] xl:min-w-[26rem] order-1 lg:order-2 shrink-0">
                <AppInput
                    aria-label="Search input"
                    type="search"
                    class="rounded-r-none rounded-l-lg flex-grow"
                    :placeholder="$t('search')"
                    v-model="search"
                ></AppInput>
                <AppButton type="submit" class="rounded-l-none rounded-r-lg">{{ $t('find') }}</AppButton>
            </form>
        </div>
    </section>
</template>

<script setup lang="ts">
const search = ref('')
const localePath = useLocalePath()

const categories = [
    { key: 'programming' },
    { key: 'design' },
    { key: 'video/audio' },
    { key: 'texts' },
    { key: 'marketing' },
    { key: 'seo' },
] as const

function searchPosts() {
    navigateTo(localePath({ name: 'search-posts', query: { query: search.value } }))
}
</script>

<style scoped>
</style>
