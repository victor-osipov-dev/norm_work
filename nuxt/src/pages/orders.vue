<template>
    <AppFilter class="mb-4" @search="applyFilter" />

    <OrderList
        :orders="orders"
        :pages="pages"
        :page="page"
        @update:page="changePage"
        @toggle-favorite="toggleFavorite"
    />
</template>

<script setup lang="ts">
import type { IOrder } from '../entities/order/order_types'
import type { IUser } from '../entities/user/user_types'
import { serializeCategories, type IFilterPayload, type IOrdersResponse } from '../shared/types'
import { getErrorMessage, getErrorStatus } from '../shared/utils/errors'

definePageMeta({
    name: 'orders',
})

usePageSeo({
    title: 'Заказы',
    description: 'Актуальные заказы на фриланс-бирже NormWork: выберите подходящую задачу, уточните бюджет и свяжитесь с заказчиком.',
})

const { $api } = useNuxtApp()
const localePath = useLocalePath()
const { data: user } = useAPI<IUser>('/user/profile', { key: 'user' })

const filter = ref<IFilterPayload>({
    query: '',
    min_price: 0,
    max_price: 100_000,
    categories: [],
})
const page = ref(1)

const params = computed(() => ({
    query: filter.value.query || undefined,
    min_price: filter.value.min_price,
    max_price: filter.value.max_price,
    category: filter.value.categories.length ? serializeCategories(filter.value.categories) : undefined,
    page: page.value,
    per_page: 10,
}))

const { data, refresh } = useAsyncData<IOrdersResponse>(
    'orders',
    () => $api<IOrdersResponse>('/orders', { query: params.value }),
    { watch: [params] },
)

const orders = computed(() => data.value?.items ?? [])
const pages = computed(() => data.value?.pages ?? 1)

function applyFilter(payload: IFilterPayload) {
    filter.value = payload
    page.value = 1
}

function changePage(newPage: number) {
    page.value = newPage
}

async function toggleFavorite(order: IOrder) {
    if (!user.value) {
        await navigateTo(localePath({ name: 'signin' }))
        return
    }

    try {
        await $api(`/orders/${order.id}/favorite`, { method: 'POST' })
        await refresh()
    } catch (error: unknown) {
        if (getErrorStatus(error) === 401) {
            await navigateTo(localePath({ name: 'signin' }))
        } else {
            console.error(getErrorMessage(error, 'Не удалось изменить избранное'))
        }
    }
}
</script>
