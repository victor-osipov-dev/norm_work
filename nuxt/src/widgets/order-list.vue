<template>
    <div class="container mx-auto px-2">
        <div class="order-list grid gap-4 mb-6">
            <AppOrder
                v-for="order in orders"
                :order
                :key="order.id"
                @toggle:is_favorite="emit('toggle-favorite', order)"></AppOrder>
        </div>

        <p v-if="!orders.length" class="text-center text-muted">Заказы не найдены</p>

        <v-pagination v-if="pages > 1" v-model="currentPage" :length="pages"></v-pagination>
    </div>
</template>

<script setup lang="ts">
import type { IOrder } from "../entities/order/order_types";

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
    @screen xl {
        grid-template-columns: max-content 800px auto;
    }
}
</style>
