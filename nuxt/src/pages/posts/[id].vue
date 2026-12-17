<template>
    <div class="container mx-auto px-2 mb-4">
        <PagePost v-if="post && post.id === postId" :post="post"></PagePost>
    </div>

    <div class="container mx-auto px-2">
        <div class="feedback-panel mb-8 bg-card border border-line rounded-2xl p-4 sm:p-6">
            <div class="flex gap-2 items-center justify-between mb-3">
                <h2 class="text-theme text-2xl font-[Montserrat] font-bold">Отзывы</h2>
                <button
                    type="button"
                    @click="openCommentArea"
                    aria-label="Добавить отзыв"
                    class="inline-flex h-9 w-9 items-center justify-center rounded-full bg-yellow-400 text-gray-900 transition-colors hover:bg-yellow-300 cursor-pointer"
                >
                    <Icon size="1.2rem" name="streamline:add-square-solid" />
                </button>
            </div>

            <p v-if="error" class="mb-3 text-sm text-red-500">{{ error }}</p>

            <template v-if="show_comment_area">
                <div class="flex flex-col gap-3 mb-6 rounded-xl bg-surface-2 p-4">
                    <button
                        type="button"
                        @click="closeCommentArea"
                        aria-label="Закрыть форму отзыва"
                        class="self-end inline-flex h-8 w-8 items-center justify-center rounded-full bg-red-500 text-white transition-colors hover:bg-red-400 cursor-pointer"
                    >
                        <Icon size="1rem" name="streamline:delete-1-solid" />
                    </button>

                    <FloatLabel variant="in">
                        <Textarea ref="comment_panel_el" v-model="comment_area_model" autoResize rows="3" class="w-full" />
                        <label for="in_label">Текст комментария</label>
                    </FloatLabel>

                    <div class="flex flex-wrap gap-4 items-center justify-between">
                        <Rating v-model="estimation">
                            <template #onicon>
                                <Icon class="text-yellow-400" name="streamline:star-1-solid"/>
                            </template>
                            <template #officon>
                                <Icon class="text-gray-400" name="streamline:star-1"/>
                            </template>
                        </Rating>

                        <AppButton :disabled="sending" @click="sendFeedback">{{ sending ? 'Отправка...' : 'Отправить' }}</AppButton>
                    </div>
                </div>
            </template>
        </div>

        <div class="feedbacks flex flex-col gap-4">
            <Feedback v-for="feedback in feedbacks" :feedback :key="feedback.user.id"></Feedback>
        </div>
    </div>
</template>

<script setup lang="ts">
import type { IFeedback } from '~/src/entities/feedback/feedback_types'
import type { IPost } from '~/src/entities/post/post_types'
import type { IUser } from '~/src/entities/user/user_types'

definePageMeta({
    name: 'post'
})

const { $api } = useNuxtApp()
const route = useRoute()
const show_comment_area = ref(false)
const comment_area_el = useTemplateRef<ComponentPublicInstance>('comment_panel_el')
const comment_area_model = ref('')
const estimation = ref(0)
const localePath = useLocalePath()
const error = ref('')
const sending = ref(false)

const { data: user } = useAPI<IUser>('/user/profile', { key: 'user' })

const postId = computed(() => Number(route.params.id))

const { data: post, refresh: refreshPost } = useAsyncData<IPost>(
    'post',
    () => $api<IPost>(`/posts/${postId.value}`),
    { watch: [postId] },
)
const { data: feedbacks, refresh: updateFeedbacks } = useAsyncData<IFeedback[]>(
    'feedbacks',
    () => $api<IFeedback[]>(`/feedbacks/${postId.value}`),
    { watch: [postId] },
)

async function sendFeedback() {
    if (!post.value?.id || estimation.value === 0 || !comment_area_model.value.trim()) {
        error.value = 'Введите текст отзыва и поставьте оценку'
        return
    }
    error.value = ''
    sending.value = true
    try {
        await $api('/posts/feedback/' + post.value.id, {
            body: {
                'text': comment_area_model.value,
                'estimation': estimation.value,
            },
            method: 'POST',
        })

        closeCommentArea()
        await Promise.all([updateFeedbacks(), refreshPost()])
    } catch (e: any) {
        error.value = e?.data?.message ?? 'Не удалось отправить отзыв'
    } finally {
        sending.value = false
    }
}

function openCommentArea() {
    if (user.value) {
        show_comment_area.value = true
        nextTick(() => comment_area_el.value?.$el?.focus())
    } else {
        navigateTo(localePath({name: 'signin'}))
    }
}

function closeCommentArea() {
    show_comment_area.value = false
    estimation.value = 0
    comment_area_model.value = ''
}
</script>

<style scoped>
</style>
