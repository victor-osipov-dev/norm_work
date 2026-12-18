<template>
    <div class="app-order gap-0 xl:grid xl:grid-cols-subgrid xl:col-span-3 bg-card border border-line rounded-2xl overflow-hidden">

        <div class="bg-surface-2 text-theme p-4 flex xl:flex-col items-center justify-between xl:justify-start border-b xl:border-b-0 xl:border-r border-line">
            <div class="flex items-center gap-1 xl:gap-0 xl:flex-col xl:mb-4">
                <AppIcon class="text-gray-400 rounded-full mr-1 xl:mr-0 xl:mb-2" name="streamline:user-circle-single-solid" size="2.5rem" />
                <p>{{ order.user.first_name }}</p>
                <p>{{ order.user.last_name }}</p>
            </div>

            <div class="flex items-center gap-1">
                <AppIcon class="text-yellow-400 mb-0.5" name="streamline:star-1-solid" size="1em" />
                <p>{{ order.user.rating }}</p>
                <p class="text-muted">({{ order.user.feedbacks_number }})</p>
            </div>
        </div>

        <div class="app-order__aside bg-card col-span-2">
            <div class="p-4 max-w-[50rem]">
                <h2 class="mb-2 text-xl font-semibold text-theme">{{ order.title }}</h2>
                <p class="break-words whitespace-pre-wrap text-muted leading-relaxed">{{ order.description }}</p>
            </div>

            <div class="p-4 pt-0 xl:pt-4 justify-between xl:justify-self-end flex xl:flex-col xl:justify-between items-end xs:items-center xl:items-end gap-4">
                <div class="flex items-center gap-4">
                    <transition name="star" mode="out-in">
                        <button
                            v-if="order.is_favorite"
                            type="button"
                            class="star-favorite inline-flex cursor-pointer border-0 bg-transparent p-0 text-yellow-400"
                            aria-label="Убрать заказ из избранного"
                            @click="emit('toggle:is_favorite')"
                        >
                            <AppIcon name="streamline:star-1-solid" size="1.5em" />
                        </button>
                        <button
                            v-else
                            type="button"
                            class="inline-flex cursor-pointer border-0 bg-transparent p-0 text-muted"
                            aria-label="Добавить заказ в избранное"
                            @click="emit('toggle:is_favorite')"
                        >
                            <AppIcon name="streamline:star-1" size="1.5em" />
                        </button>
                    </transition>

                    <div class="flex items-center gap-1 text-muted">
                        <AppIcon name="uil:comment-alt-message" size="1.5rem" class="mt-1" />
                        <p>{{ order.number_feedbacks }}</p>
                    </div>
                </div>

                <div class="flex flex-col xs:flex-row gap-2 xs:gap-4 xs:items-center xl:gap-6">
                    <p class="font-[Montserrat] font-bold md:text-lg xs:text-base sm:text-lg text-theme whitespace-nowrap">{{ format(order.min_price) }} – {{ format(order.max_price) }} ₽</p>

                    <AppButton @click="openContact">Связаться</AppButton>
                </div>
            </div>
        </div>

        <ContactModal
            v-if="contactOpen"
            target-type="order"
            :target-id="order.id"
            :target-title="order.title"
            @close="contactOpen = false"
        />

    </div>
</template>

<script setup lang="ts">
import { format } from '~/src/shared/utils/text'
import type { IOrder } from './order_types'
import type { IUser } from '../user/user_types'

defineProps<{
    order: IOrder
}>()

const emit = defineEmits<{
    (e: 'toggle:is_favorite'): void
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
</script>

<style scoped>
.star-enter-active {
    transition: opacity 0.5s;
}

.star-favorite.star-enter-from {
    opacity: 0;
}

.app-order__aside {
    display: grid;
    grid-template-columns: subgrid;
}
</style>
