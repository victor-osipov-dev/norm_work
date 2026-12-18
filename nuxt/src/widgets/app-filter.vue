<template>
    <div class="container mx-auto px-2">
        <div class="bg-card border border-line p-4 sm:p-5 gap-4 sm:gap-6 rounded-2xl flex flex-col lg:flex-row lg:items-end justify-between shadow-sm">
            <div class="flex flex-col md:flex-row gap-4 md:gap-6 flex-1">
                <div class="w-full md:w-[20rem] shrink-0">
                    <p class="text-sm font-[Montserrat] mb-2 flex justify-between font-semibold text-theme">
                        <span class="text-muted">Цена: </span>
                        <span>
                            {{ format(range[0]) }} –
                            {{ format(range[1]) }} ₽
                        </span>
                    </p>

                    <div class="h-[32px]">
                        <AppRangeSlider v-model="range" :step="1000" :min="0" :max="100_000" />
                    </div>
                </div>

                <div class="w-full md:w-[20rem] shrink-0">
                    <CategorySelect v-model="selectedCategories" label="Категория" />
                </div>
            </div>

            <form @submit.prevent="emitSearch" class="flex w-full lg:w-auto min-h-11 md:items-stretch lg:min-w-[20rem] xl:min-w-[24rem] shrink-0">
                <AppInput
                    v-model="search"
                    class="rounded-r-none rounded-l-lg flex-grow"
                    :placeholder="$t('search')"
                />
                <AppButton type="submit" class="rounded-l-none rounded-r-lg">{{ $t('find') }}</AppButton>
            </form>
        </div>
    </div>
</template>

<script setup lang="ts">
import { normalizeCategories, type Categories, type IFilterPayload } from '../shared/types'
import { format } from '../shared/utils/text'

const route = useRoute()

const emit = defineEmits<{
    (e: 'search', payload: IFilterPayload): void
}>()

const range = ref<[number, number]>([0, 50_000])
const search = ref(typeof route.query.query === 'string' ? route.query.query : '')
const selectedCategories = ref<Categories[]>(normalizeCategories(route.query.category))

function emitSearch() {
    emit('search', {
        query: search.value.trim(),
        min_price: range.value[0],
        max_price: range.value[1],
        categories: selectedCategories.value,
    })
}
</script>
