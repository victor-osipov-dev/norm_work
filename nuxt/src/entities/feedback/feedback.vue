<template>
    <div class="bg-card border border-line rounded-2xl p-4 sm:p-5">
        <div class="flex items-center gap-3 mb-3">
            <img
                v-if="feedback.user.avatar"
                class="h-12 w-12 rounded-full object-cover"
                :src="feedback.user.avatar"
                :alt="userName"
            >
            <AppIcon v-else class="text-gray-400 rounded-full" name="streamline:user-circle-single-solid" size="3rem" />

            <div class="text-lg font-medium flex gap-1 text-muted">
                <p>{{ feedback.user.first_name }}</p>
                <p>{{ feedback.user.last_name }}</p>
            </div>
        </div>

        <div class="flex flex-col gap-2">
            <div v-for="row in rows" :key="row.id" class="bg-surface-2 rounded-xl p-4 flex flex-col gap-2">
                <div class="flex gap-4 items-center">
                    <AppRating readonly :model-value="row.estimation" :aria-label="`Оценка: ${row.estimation} из 5`" />

                    <p class="text-muted text-sm">{{ new Date(row.created_at).toLocaleDateString('ru-RU') }}</p>
                </div>

                <p class="leading-relaxed">{{ row.text }}</p>

                <div v-if="row.files?.length" class="flex flex-wrap gap-4">
                    <img
                        v-for="file in row.files"
                        :key="file"
                        class="h-[10rem] rounded-lg object-cover"
                        :src="file"
                        loading="lazy"
                        decoding="async"
                        alt="Результат работы"
                    >
                </div>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import type { IFeedback } from './feedback_types'

const props = defineProps<{
    feedback: IFeedback
}>()

const rows = computed(() => props.feedback.data.toReversed())

const userName = computed(() => {
    const user = props.feedback.user
    return `${user.first_name} ${user.last_name}`.trim()
})
</script>
