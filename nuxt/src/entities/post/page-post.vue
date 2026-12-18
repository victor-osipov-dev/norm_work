<template>
    <article class="bg-card border border-line rounded-2xl p-4 sm:p-6 flex flex-col lg:flex-row gap-6 lg:gap-8 shadow-sm">
        <div class="lg:w-[45%] shrink-0 flex flex-col gap-4">
            <div v-if="image" :class="{ hidden: !imageLoaded }" class="overflow-hidden rounded-xl border border-line">
                <img
                    ref="imageEl"
                    class="app-post__img w-full max-h-[22rem] object-cover"
                    :src="image"
                    :alt="post.title"
                    referrerpolicy="no-referrer"
                    @load="imageLoaded = true"
                    @error="imageFailed = true"
                >
            </div>

            <div class="rounded-xl overflow-hidden border border-line">
                <div class="flex items-center justify-between gap-2 px-4 py-3 text-white" style="background-color: var(--color-price-bg)">
                    <p class="text-yellow-400 text-lg font-bold font-[Montserrat] whitespace-nowrap">{{ format(post.min_price) }} – {{ format(post.max_price) }} ₽</p>

                    <div class="flex items-center gap-1 text-sm text-gray-300">
                        <AppIcon class="text-yellow-400" name="streamline:star-1-solid" size="1em" />
                        <span class="font-medium text-white">{{ post.rating }}</span>
                        <span>({{ post.feedbacks_number }})</span>
                    </div>
                </div>

                <div class="p-4 flex flex-wrap gap-4 justify-between items-center">
                    <div class="flex items-center gap-3 min-w-0">
                        <img
                            v-if="post.user?.avatar"
                            class="h-12 w-12 rounded-full object-cover"
                            :src="post.user.avatar"
                            :alt="userName"
                        >
                        <AppIcon v-else class="text-gray-400 rounded-full shrink-0" name="streamline:user-circle-single-solid" size="3rem" />

                        <div class="text-lg flex gap-1 text-muted truncate">
                            <p>{{ post.user?.first_name }}</p>
                            <p>{{ post.user?.last_name }}</p>
                        </div>
                    </div>

                    <AppButton @click="openContact">Связаться</AppButton>
                </div>
            </div>
        </div>

        <div class="flex-1 min-w-0">
            <h1 class="text-2xl sm:text-3xl font-[Montserrat] font-bold mb-4 text-theme">{{ post.title }}</h1>
            <div class="app-post__description whitespace-pre-wrap max-w-[50rem] flex flex-col gap-4 text-muted leading-relaxed">
                <p v-for="(row, index) in description_arr" :key="index">{{ row }}</p>
            </div>
        </div>

        <ContactModal
            v-if="contactOpen"
            target-type="post"
            :target-id="post.id"
            :target-title="post.title"
            @close="contactOpen = false"
        />
    </article>
</template>

<script setup lang="ts">
import { format } from '~/src/shared/utils/text'
import type { IPost } from './post_types'
import type { IUser } from '../user/user_types'

const props = defineProps<{
    post: IPost
}>()

const localePath = useLocalePath()
const { data: user } = useAPI<IUser>('/user/profile', { key: 'user' })
const contactOpen = ref(false)

async function openContact() {
    if (!user.value) {
        await navigateTo(localePath({ name: 'signin' }))
        return
    }
    contactOpen.value = true
}

const imageFailed = ref(false)
const imageLoaded = ref(false)
const imageEl = ref<HTMLImageElement | null>(null)

watch(() => props.post.id, () => {
    imageFailed.value = false
    imageLoaded.value = false
})

const image = computed(() => {
    if (imageFailed.value) return ''
    return props.post.images?.find((src) => typeof src === 'string' && src.trim()) ?? ''
})

const userName = computed(() => {
    const user = props.post.user
    return user ? `${user.first_name} ${user.last_name}`.trim() : 'Исполнитель'
})

onMounted(() => {
    if (!imageEl.value?.complete) return
    if (imageEl.value.naturalWidth === 0) {
        imageFailed.value = true
    } else {
        imageLoaded.value = true
    }
})

const description_arr = computed(() => {
    return props.post.description
        .split('\n')
        .map((row) => row.trim())
        .filter((row) => row !== '')
})
</script>
