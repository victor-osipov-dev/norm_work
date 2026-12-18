<template>
    <div class="container mx-auto px-2">
        <div class="order-list grid gap-4 mb-6">
            <AppOrder
                v-for="order in orders"
                :key="order.id"
                :order="order"
                @toggle:is_favorite="emit('toggle-favorite', order)"
            />
        </div>

        <p v-if="!orders.length" class="text-center text-muted">Заказы не найдены</p>

        <AppPagination
            v-if="pages > 1"
            v-model="currentPage"
            :length="pages"
        />
    </div>
</template>

<script setup lang="ts">
import type { IOrder } from '../entities/order/order_types'

const props = defineProps<{
    orders: IOrder[]
    pages: number
    page: number
}>()

const emit = defineEmits<{
    (e: 'toggle-favorite', order: IOrder): void
    (e: 'update:page', page: number): void
}>()

const currentPage = computed({
    get: () => props.page,
    set: (value: number) => emit('update:page', value),
})
</script>

<style scoped>
.order-list {
    display: grid;
}

@media (min-width: 1280px) {
    .order-list {
        grid-template-columns: max-content 800px auto;
    }
}
</style>
