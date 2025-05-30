<template>
    <div class="container mx-auto mb-4">
        <PagePost v-if="post && is_old_post" :post="post"></PagePost>
    </div>

    <div class="container mx-auto">
        <div class="feedback-panel mb-8">
            <div class="flex gap-2 items-center">
                <h2 class="text-theme mb-2 text-2xl">Отзывы</h2>
                <Icon @click="openCommentArea" class="bg-yellow-400 cursor-pointer mb-1" size="1.2rem" name="streamline:add-square-solid"/>
            </div>

            <template v-if="show_comment_area"> 
                <Icon  @click="closeCommentArea" class="bg-red-600 cursor-pointer mb-1 self-center justify-self-end" size="1.2rem" name="streamline:delete-1-solid"/>

                <FloatLabel class="mb-2 col-span-2" variant="in">
                    <Textarea ref="comment_panel_el" v-model="comment_area_model" autoResize rows="2" cols="45"/>
                    <label for="in_label">Текст комментария</label>
                </FloatLabel>

                <Rating v-model="estimation">
                    <template #onicon>
                        <Icon class="bg-yellow-400" name="streamline:star-1-solid"/>
                    </template>
                    <template #officon>
                        <Icon class="text-gray-600" name="streamline:star-1"/>
                    </template>
                </Rating>

                <AppButton @click="sendFeedback">Отправить</AppButton>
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
const user = useNuxtData<IUser>('user')


async function sendFeedback() {
    if (post.value?.id && estimation.value !== 0 && comment_area_model.value) {
        await $api('/posts/feedback/' + post.value.id, { 
            body: {
                'text': comment_area_model.value,
                'estimation': estimation.value,
            }, 
            method: 'POST',
        })

        closeCommentArea()
        updateFeedbacks()
    }
}

function openCommentArea() {
    if (user.data.value) {
        show_comment_area.value = true
        nextTick(() => comment_area_el.value?.$el.focus())
    } else {
        navigateTo(localePath({name: 'signin'}))
    }
}

function closeCommentArea() {
    show_comment_area.value = false
    estimation.value = 0
    comment_area_model.value = ''
}

const is_old_post = computed(() => +route.params.id == post.value?.id)
const { data: post } = useAsyncData<IPost>('post', () => $api('/posts/' + +route.params.id))
const { data: feedbacks, refresh: updateFeedbacks } = useAsyncData('feedbacks', () => $fetch<IFeedback[]>('http://localhost:8000/feedbacks/' + +route.params.id))
</script>

<style scoped>
.feedback-panel {
    display: grid;
    grid-template-columns: auto auto;
    width: max-content;
}
</style>