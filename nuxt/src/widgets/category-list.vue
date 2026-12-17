<template>
    <div :id="post_type" class="container mx-auto px-2">
        <div class="flex justify-between items-center mb-4 mt-1">
            <h2 class="text-2xl font-[Montserrat] font-bold text-theme">
                <NuxtLinkLocale :to="{ name: 'posts', params: { type: post_type } }">{{ $t(post_type) }}</NuxtLinkLocale>
            </h2>

            <NuxtLinkLocale
                :to="{ name: 'posts', params: { type: post_type } }"
                aria-label="Все объявления"
                class="group inline-flex h-9 w-9 items-center justify-center rounded-full border border-line bg-surface-2 text-theme transition-colors hover:border-yellow-400 hover:bg-yellow-400 hover:text-gray-900"
            >
                <span class="arrow-link"></span>
            </NuxtLinkLocale>
        </div>
        <CategoryPostList :posts="posts"></CategoryPostList>
    </div>
</template>

<script lang="ts" setup>
import type { IPost } from '../entities/post/post_types';
import type { Categories } from '../shared/types';

defineProps<{
    post_type: Categories,
    posts: IPost[] | null
}>()
</script>

<style lang="scss" scoped>
.arrow-link {
    display: block;
    width: 1.15rem;
    height: 1.15rem;
    background-color: currentColor;
    mask-image: url('~/src/shared/img/arrow-right.png');
    mask-position: center;
    mask-size: contain;
    mask-repeat: no-repeat;
}
</style>
