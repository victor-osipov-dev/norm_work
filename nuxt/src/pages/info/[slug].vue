<template>
    <div v-if="page" class="container mx-auto px-2 max-w-3xl">
        <h1 class="mb-4 text-2xl sm:text-3xl font-[Montserrat] font-bold text-theme">{{ page.title }}</h1>

        <article class="p-5 sm:p-6 rounded-2xl bg-card border border-line shadow-sm flex flex-col gap-4">
            <template v-for="(block, blockIndex) in page.blocks" :key="blockIndex">
                <h2 v-if="block.heading" class="text-xl font-[Montserrat] font-semibold text-theme">
                    {{ block.heading }}
                </h2>
                <p
                    v-for="(paragraph, paragraphIndex) in block.paragraphs"
                    :key="paragraphIndex"
                    class="text-muted leading-relaxed whitespace-pre-line"
                >
                    {{ paragraph }}
                </p>
            </template>
        </article>
    </div>
</template>

<script setup lang="ts">
import { infoPages, type InfoPageSlug } from '~/src/shared/info-pages'

definePageMeta({
    name: 'info',
})

const route = useRoute()
const page = computed(() => {
    const slug = String(route.params.slug || '')
    return infoPages[slug as InfoPageSlug] ?? null
})

if (!page.value) {
    throw createError({
        statusCode: 404,
        statusMessage: 'Страница не найдена',
        fatal: true,
    })
}

usePageSeo({
    title: () => page.value?.title ?? 'Информация',
    description: () => page.value?.description ?? 'Информация о сервисе NormWork.',
})
</script>
