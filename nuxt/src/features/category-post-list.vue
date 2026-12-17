<template>
    <div class="post-list">
        <div class="posts">
            <AppPost v-for="post in posts" :key="post.id" :post="post"></AppPost>
        </div>
    </div>
</template>

<script lang="ts" setup>
import type { IPost } from '../entities/post/post_types';

defineProps<{
    posts: IPost[] | null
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
