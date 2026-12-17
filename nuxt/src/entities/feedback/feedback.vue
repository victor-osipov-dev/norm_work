<template>
    <div class="bg-card border border-line rounded-2xl p-4 sm:p-5">
        <div class="flex items-center gap-3 mb-3">
            <img v-if="feedback.user.avatar" class="h-12 w-12 rounded-full object-cover" :src="feedback.user.avatar" alt="avatar">
            <Icon v-else class="text-gray-400 rounded-full" name="streamline:user-circle-single-solid" size="3rem" />

            <div class="text-lg font-medium flex gap-1 text-muted">
                <p>{{ feedback.user.first_name }}</p>
                <p>{{ feedback.user.last_name }}</p>
            </div>
        </div>

        <div class="flex flex-col gap-2">
            <div class="bg-surface-2 rounded-xl p-4 flex flex-col gap-2" v-for="row in rows" :key="row.id">
                <div class="flex gap-4 items-center">
                    <Rating readonly v-model="row.estimation">
                        <template #onicon>
                            <Icon class="text-yellow-400 cursor-auto" name="streamline:star-1-solid"/>
                        </template>
                        <template #officon>
                            <Icon class="text-gray-400 cursor-auto" name="streamline:star-1"/>
                        </template>
                    </Rating>

                    <p class="text-muted text-sm">{{ new Date(row.created_at).toLocaleDateString() }}</p>
                </div>

                <p class="leading-relaxed">{{ row.text }}</p>

                <div class="flex flex-wrap gap-4">
                    <img class="h-[10rem] rounded-lg object-cover" v-for="file in row.files" :key="file" :src="file" alt="result-file">
                </div>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import type { IFeedback } from './feedback_types';

const props = defineProps<{
    feedback: IFeedback
}>()

const rows = computed(() => {
    return props.feedback.data.toReversed()
})
</script>

<style scoped>
</style>
