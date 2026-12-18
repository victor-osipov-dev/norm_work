<template>
    <div class="container mx-auto px-2 mb-4 max-w-3xl">
        <h1 class="mb-4 text-2xl font-[Montserrat] font-bold text-theme">Новое объявление</h1>

        <form
            class="bg-card border border-line rounded-2xl p-5 sm:p-6 shadow-sm flex flex-col gap-4"
            @submit.prevent="submit"
        >
            <p v-if="error" class="text-sm text-red-500" role="alert">{{ error }}</p>

            <div class="flex flex-col gap-2">
                <label for="post-title" class="text-sm font-medium text-muted">Заголовок</label>
                <AppInput
                    id="post-title"
                    v-model="form.title"
                    maxlength="200"
                    placeholder="Например, верстка лендинга на Vue"
                />
            </div>

            <AppTextarea
                v-model="form.description"
                label="Описание услуги"
                :rows="6"
            />

            <div class="grid gap-4 sm:grid-cols-2">
                <div class="flex flex-col gap-2">
                    <label for="post-category" class="text-sm font-medium text-muted">Категория</label>
                    <select
                        id="post-category"
                        v-model="form.category"
                        class="app-input rounded-md px-3 py-2 text-sm min-h-11 w-full"
                    >
                        <option value="" disabled>Выберите категорию</option>
                        <option v-for="category in categories" :key="category.key" :value="category.key">
                            {{ $t(category.key) }}
                        </option>
                    </select>
                </div>

                <div class="flex flex-col gap-2">
                    <label for="post-image" class="text-sm font-medium text-muted">Ссылка на изображение</label>
                    <AppInput
                        id="post-image"
                        v-model="form.imageUrl"
                        type="url"
                        placeholder="https://example.com/image.webp"
                    />
                </div>
            </div>

            <div class="grid gap-4 sm:grid-cols-2">
                <div class="flex flex-col gap-2">
                    <label for="post-min-price" class="text-sm font-medium text-muted">Цена от, ₽</label>
                    <AppInput
                        id="post-min-price"
                        v-model="form.minPrice"
                        type="number"
                        min="0"
                        placeholder="0"
                    />
                </div>

                <div class="flex flex-col gap-2">
                    <label for="post-max-price" class="text-sm font-medium text-muted">Цена до, ₽</label>
                    <AppInput
                        id="post-max-price"
                        v-model="form.maxPrice"
                        type="number"
                        min="0"
                        placeholder="10000"
                    />
                </div>
            </div>

            <div class="flex flex-wrap justify-end gap-3">
                <AppButton variant="secondary" @click="cancel">Отмена</AppButton>
                <AppButton type="submit" :disabled="pending">{{ pending ? 'Публикация...' : 'Опубликовать' }}</AppButton>
            </div>
        </form>
    </div>
</template>

<script setup lang="ts">
import type { IPost } from '~/src/entities/post/post_types'
import type { Categories } from '~/src/shared/types'
import type { IUser } from '~/src/entities/user/user_types'
import { categories } from '~/src/shared/consts'
import { getErrorMessage, getErrorStatus } from '~/src/shared/utils/errors'

definePageMeta({
    name: 'create-post',
})

usePageSeo({
    title: 'Новое объявление',
    description: 'Разместите объявление о своей услуге на NormWork.',
    noindex: true,
})

const { $api } = useNuxtApp()
const localePath = useLocalePath()
const { data: user } = await useAPI<IUser>('/user/profile', { key: 'user' })

if (!user.value) {
    await navigateTo(localePath({ name: 'signin' }))
}

const form = ref({
    title: '',
    description: '',
    category: '' as Categories | '',
    minPrice: '',
    maxPrice: '',
    imageUrl: '',
})
const error = ref('')
const pending = ref(false)

async function submit() {
    const title = form.value.title.trim()
    const description = form.value.description.trim()
    if (title.length < 3) {
        error.value = 'Введите заголовок (минимум 3 символа)'
        return
    }
    if (!description) {
        error.value = 'Добавьте описание услуги'
        return
    }
    if (!form.value.category) {
        error.value = 'Выберите категорию'
        return
    }

    const minPrice = Number(form.value.minPrice)
    const maxPrice = Number(form.value.maxPrice)
    if (!Number.isFinite(minPrice) || !Number.isFinite(maxPrice) || minPrice < 0 || maxPrice < 0) {
        error.value = 'Укажите корректные цены'
        return
    }
    if (maxPrice < minPrice) {
        error.value = 'Максимальная цена не может быть меньше минимальной'
        return
    }

    error.value = ''
    pending.value = true
    try {
        const created = await $api<IPost>('/posts', {
            method: 'POST',
            body: {
                title,
                description,
                type: form.value.category,
                min_price: minPrice,
                max_price: maxPrice,
                images: form.value.imageUrl.trim() ? [form.value.imageUrl.trim()] : [],
            },
        })

        clearNuxtData('posts_by_category')
        clearNuxtData('category-posts')
        clearNuxtData('search-posts')
        await navigateTo(localePath({ name: 'post', params: { id: created.id } }))
    } catch (requestError: unknown) {
        if (getErrorStatus(requestError) === 401) {
            await navigateTo(localePath({ name: 'signin' }))
            return
        }
        error.value = getErrorMessage(requestError, 'Не удалось опубликовать объявление')
    } finally {
        pending.value = false
    }
}

function cancel() {
    navigateTo(localePath({ name: 'profile' }))
}
</script>
