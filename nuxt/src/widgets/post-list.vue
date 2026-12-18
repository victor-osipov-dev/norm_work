<template>
    <div class="container mx-auto px-2">
        <div class="post-grid">
            <AppPost v-for="post in posts" :key="post.id" :post="post" />
        </div>
    </div>
</template>

<script setup lang="ts">
import type { IPost } from '../entities/post/post_types'

defineProps<{
    posts: IPost[]
}>()
</script>
