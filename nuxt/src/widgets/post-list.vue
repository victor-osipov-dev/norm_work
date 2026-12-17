<template>
    <div class="container mx-auto px-2">
        <div class="posts">
            <AppPost v-for="post in posts" :key="post.id" :post="post"></AppPost>
        </div>
    </div>
</template>

<script setup lang="ts">
import type { IPost } from '../entities/post/post_types';

defineProps<{
    posts: IPost[]
}>()
</script>

<style scoped>
.posts {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
    column-gap: 1rem;
    row-gap: 0;
}
</style>
