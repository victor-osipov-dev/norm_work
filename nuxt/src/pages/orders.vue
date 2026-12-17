<template>
    <AppFilter @search="applyFilter" class="mb-4"></AppFilter>

    <OrderList
        :orders="orders"
        :pages="pages"
        :page="page"
        @update:page="changePage"
        @toggle-favorite="toggleFavorite"></OrderList>
</template>

<script setup lang="ts">
import type { IOrder } from '../entities/order/order_types';
import type { IUser } from '../entities/user/user_types';
import type { IFilterPayload } from '../shared/types';

definePageMeta({
    name: 'orders'
})

interface IOrdersResponse {
    items: IOrder[]
    total: number
    page: number
    per_page: number
    pages: number
}

const { $api } = useNuxtApp()
const localePath = useLocalePath()
const { data: user } = useAPI<IUser>('/user/profile', { key: 'user' })

const filter = ref<IFilterPayload>({
    query: '',
    min_price: 0,
    max_price: 100_000,
    category: null,
})
const page = ref(1)

const params = computed(() => ({
    query: filter.value.query || undefined,
    min_price: filter.value.min_price,
    max_price: filter.value.max_price,
    category: filter.value.category ?? undefined,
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
    } catch (e: any) {
        if (e?.statusCode === 401 || e?.status === 401) {
            await navigateTo(localePath({ name: 'signin' }))
        }
    }
}
</script>

<style scoped>

</style>
