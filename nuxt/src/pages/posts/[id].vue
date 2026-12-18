<template>
    <div class="container mx-auto px-2 mb-4">
        <PagePost v-if="post && post.id === postId" :post="post" />
    </div>

    <div class="container mx-auto px-2">
        <section class="feedback-panel mb-8 bg-card border border-line rounded-2xl p-4 sm:p-6">
            <div class="flex gap-2 items-center justify-between mb-3">
                <h2 class="text-theme text-2xl font-[Montserrat] font-bold">Отзывы</h2>
                <button
                    type="button"
                    class="inline-flex h-9 w-9 items-center justify-center rounded-full bg-yellow-400 text-gray-900 transition-colors hover:bg-yellow-300 cursor-pointer"
                    aria-label="Добавить отзыв"
                    @click="openCommentArea"
                >
                    <AppIcon size="1.2rem" name="streamline:add-square-solid" />
                </button>
            </div>

            <p v-if="error" class="mb-3 text-sm text-red-500" role="alert">{{ error }}</p>

            <template v-if="showCommentArea">
                <div class="flex flex-col gap-3 mb-6 rounded-xl bg-surface-2 p-4">
                    <button
                        type="button"
                        class="self-end inline-flex h-8 w-8 items-center justify-center rounded-full bg-red-500 text-white transition-colors hover:bg-red-400 cursor-pointer"
                        aria-label="Закрыть форму отзыва"
                        @click="closeCommentArea"
                    >
                        <AppIcon size="1rem" name="streamline:delete-1-solid" />
                    </button>

                    <AppTextarea
                        ref="commentPanelEl"
                        v-model="commentAreaModel"
                        class="w-full"
                        label="Текст комментария"
                        :rows="3"
                    />

                    <div class="flex flex-wrap gap-4 items-center justify-between">
                        <AppRating v-model="estimation" aria-label="Оценка" />

                        <AppButton :disabled="sending" @click="sendFeedback">{{ sending ? 'Отправка...' : 'Отправить' }}</AppButton>
                    </div>
                </div>
            </template>
        </section>

        <div class="feedbacks flex flex-col gap-4">
            <Feedback
                v-for="(feedback, index) in feedbacks"
                :key="`${feedback.user.id}-${index}`"
                :feedback="feedback"
            />
        </div>
    </div>
</template>

<script setup lang="ts">
import type { IFeedback } from '~/src/entities/feedback/feedback_types'
import type { IPost } from '~/src/entities/post/post_types'
import type { IUser } from '~/src/entities/user/user_types'
import { getErrorMessage } from '~/src/shared/utils/errors'

definePageMeta({
    name: 'post',
})

const { $api } = useNuxtApp()
const route = useRoute()
const localePath = useLocalePath()
const showCommentArea = ref(false)
const commentPanelEl = useTemplateRef<{ focus: () => void }>('commentPanelEl')
const commentAreaModel = ref('')
const estimation = ref(0)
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

const seoDescription = computed(() => {
    const text = post.value?.description?.replace(/\s+/g, ' ').trim() ?? ''
    if (!text) return 'Объявление исполнителя на фриланс-бирже NormWork: описание услуги, стоимость и отзывы.'
    return text.length > 160 ? `${text.slice(0, 157).trim()}…` : text
})

const seoImage = computed(() => post.value?.images?.find((src) => typeof src === 'string' && src.trim()))

const { canonical } = usePageSeo({
    title: () => post.value?.title || 'Объявление',
    description: seoDescription,
    image: seoImage,
    type: 'article',
})

useJsonLd(computed<Record<string, unknown>>(() => {
    if (!post.value) {
        return {
            '@context': 'https://schema.org',
            '@type': 'WebPage',
            name: 'Объявление',
            url: canonical.value,
        }
    }

    const item = post.value
    const providerName = item.user
        ? `${item.user.first_name} ${item.user.last_name}`.trim()
        : 'Исполнитель'
    const schema: Record<string, unknown> = {
        '@context': 'https://schema.org',
        '@type': 'Service',
        name: item.title,
        description: item.description,
        url: canonical.value,
        mainEntityOfPage: canonical.value,
        category: item.type,
        provider: {
            '@type': 'Person',
            name: providerName,
        },
        offers: {
            '@type': 'Offer',
            priceCurrency: 'RUB',
            price: item.min_price,
            priceSpecification: {
                '@type': 'PriceSpecification',
                minPrice: item.min_price,
                maxPrice: item.max_price,
                priceCurrency: 'RUB',
            },
        },
    }

    if (seoImage.value) schema.image = seoImage.value
    if (item.rating != null && item.feedbacks_number > 0) {
        schema.aggregateRating = {
            '@type': 'AggregateRating',
            ratingValue: item.rating,
            reviewCount: item.feedbacks_number,
        }
    }

    return schema
}))

async function sendFeedback() {
    if (!post.value?.id || estimation.value === 0 || !commentAreaModel.value.trim()) {
        error.value = 'Введите текст отзыва и поставьте оценку'
        return
    }
    error.value = ''
    sending.value = true
    try {
        await $api(`/posts/feedback/${post.value.id}`, {
            body: {
                text: commentAreaModel.value,
                estimation: estimation.value,
            },
            method: 'POST',
        })

        closeCommentArea()
        await Promise.all([updateFeedbacks(), refreshPost()])
    } catch (requestError: unknown) {
        error.value = getErrorMessage(requestError, 'Не удалось отправить отзыв')
    } finally {
        sending.value = false
    }
}

function openCommentArea() {
    if (user.value) {
        showCommentArea.value = true
        nextTick(() => commentPanelEl.value?.focus())
    } else {
        navigateTo(localePath({ name: 'signin' }))
    }
}

function closeCommentArea() {
    showCommentArea.value = false
    estimation.value = 0
    commentAreaModel.value = ''
}
</script>
