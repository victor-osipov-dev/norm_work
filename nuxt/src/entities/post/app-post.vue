<template>
    <article class="app-post">
        <div class="app-post__shell bg-card border border-line rounded-xl overflow-hidden flex flex-col transition-all duration-200 hover:-translate-y-0.5 hover:shadow-lg">
            <div class="app-post__media relative overflow-hidden">
                <NuxtLinkLocale
                    v-if="image"
                    :to="{ name: 'post', params: { id: post.id } }"
                    :class="imageLoaded ? 'relative z-10 block aspect-[16/9] w-full overflow-hidden' : 'hidden'"
                >
                    <img
                        ref="imageEl"
                        class="app-post__img w-full h-full object-cover transition-transform duration-300 hover:scale-[1.03]"
                        :src="image"
                        :alt="post.title"
                        referrerpolicy="no-referrer"
                        @load="imageLoaded = true"
                        @error="imageFailed = true"
                    >
                </NuxtLinkLocale>
                <div v-show="!imageLoaded" class="app-post__placeholder absolute inset-0" aria-hidden="true"></div>
            </div>

            <div class="app-post__meta flex items-center justify-between gap-2 px-4 py-2.5 text-white" style="background-color: var(--color-price-bg)">
                <p class="text-yellow-400 font-bold text-base sm:text-lg whitespace-nowrap">
                    {{ format(post.min_price) }} – {{ format(post.max_price) }} ₽
                </p>

                <div v-if="post.feedbacks_number" class="flex items-center gap-1 text-sm text-gray-300">
                    <Icon class="text-yellow-400" name="streamline:star-1-solid" size="1em" />
                    <span class="font-medium text-white">{{ post.rating }}</span>
                    <span>({{ post.feedbacks_number }})</span>
                </div>
            </div>

            <div class="flex flex-col gap-2 p-4 flex-1">
                <h3 class="text-base sm:text-lg font-semibold leading-snug line-clamp-2 min-h-[2.75em] break-words">
                    <NuxtLinkLocale
                        :to="{ name: 'post', params: { id: post.id } }"
                        class="transition-colors hover:text-yellow-500"
                    >{{ post.title }}</NuxtLinkLocale>
                </h3>
                <p class="text-sm leading-relaxed text-muted line-clamp-4 break-words">{{ post.description }}</p>
            </div>
        </div>
    </article>
</template>

<script setup lang="ts">
import { format } from '~/src/shared/utils/text';
import type { IPost } from './post_types';

const props = defineProps<{
    post: IPost
}>()

const imageFailed = ref(false)
const imageLoaded = ref(false)
const imageEl = ref<HTMLImageElement | null>(null)
const image = computed(() => {
    if (imageFailed.value) return ''
    return props.post.images?.find((src) => typeof src === 'string' && src.trim()) ?? ''
})

onMounted(() => {
    if (!imageEl.value?.complete) return
    if (imageEl.value.naturalWidth === 0) {
        imageFailed.value = true
    } else {
        imageLoaded.value = true
    }
})
</script>

<style scoped lang="scss">
.app-post {
    display: grid;
    grid-row: span 4;
    grid-template-rows: subgrid;
    row-gap: 0;
    scroll-snap-align: start;
}

.app-post::after {
    content: '';
    grid-row: 4;
    height: 1rem;
}

.app-post__shell {
    grid-row: 1 / span 3;
    display: grid;
    grid-template-rows: subgrid;
    row-gap: 0;
}

.app-post__placeholder {
    background:
        radial-gradient(circle at 50% 45%, rgba(250, 204, 21, 0.1), transparent 55%),
        linear-gradient(135deg, var(--color-surface-2), var(--color-card));
}
</style>
