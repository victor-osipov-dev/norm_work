<template>
    <div class="container mx-auto px-2">
        <div class="bg-card border border-line p-4 sm:p-5 gap-4 sm:gap-6 rounded-2xl flex flex-col lg:flex-row lg:items-end justify-between shadow-sm">
            <div class="flex flex-col md:flex-row gap-4 md:gap-6 flex-1">
                <div class="w-full md:w-[20rem] shrink-0">
                    <p class="text-sm font-[Montserrat] mb-2 flex justify-between font-semibold text-theme">
                        <span class="text-muted">Цена: </span>
                        <span>
                            {{ range[0].toLocaleString("ru-RU") }} –
                            {{ range[1].toLocaleString("ru-RU") }} ₽
                        </span>
                    </p>

                    <div class="h-[32px]">
                        <ClientOnly>
                            <v-range-slider theme="light" hide-details v-model="range" :step="1000" :min="0" :max="100_000"></v-range-slider>
                        </ClientOnly>
                    </div>
                </div>

                <div class="w-full md:w-[20rem] shrink-0">
                    <FloatLabel variant="in">
                        <TreeSelect theme="light" ref="select_el" filter show-clear v-model="selectedValue" :options="subcategories" selectionMode="checkbox" class="w-full" />
                        <label for="over_label">Категория</label>
                    </FloatLabel>
                </div>
            </div>

            <form @submit.prevent="emitSearch" class="flex w-full lg:w-auto min-h-11 md:items-stretch lg:min-w-[20rem] xl:min-w-[24rem] shrink-0">
                <AppInput @focus="onFocus" class="rounded-r-none rounded-l-lg flex-grow"
                    :placeholder="$t('search')" v-model="search"></AppInput>
                <AppButton type="submit" class="rounded-l-none rounded-r-lg">{{ $t('find') }}</AppButton>
            </form>
        </div>
    </div>
</template>

<script setup lang="ts">
import { subcategories } from '../shared/consts';
import type { Categories, IFilterPayload } from '../shared/types';

const select_el = useTemplateRef('select_el')
const route = useRoute()

const emit = defineEmits<{
    (e: 'search', payload: IFilterPayload): void
}>()

const validCategories: Categories[] = ['programming', 'design', 'video/audio', 'texts', 'marketing', 'seo']

async function onFocus(event: any) {
    const unwatch = watchEffect(() => {
        // @ts-ignore
        if (select_el.value?.focused) {
            event.target.focus()
        }
    })
    setTimeout(() => unwatch(), 100)
}

const range = ref([0, 50_000]);
const search = ref(typeof route.query.query === 'string' ? route.query.query : '');

const selectedValue = ref<unknown>(null);

function selectedCategory(): Categories | null {
    const value = selectedValue.value
    if (!value) return null
    const first = Array.isArray(value) ? value[0] : value
    const key = typeof first === 'string' ? first : (first as any)?.key
    if (typeof key !== 'string') return null
    const base = key.split('_')[0]
    return validCategories.includes(base as Categories) ? (base as Categories) : null
}

function emitSearch() {
    emit('search', {
        query: search.value.trim(),
        min_price: range.value[0],
        max_price: range.value[1],
        category: selectedCategory(),
    })
}
</script>

<style scoped>
.green {
    color: green;
}

:deep(.p-treeselect) {
    --p-treeselect-background: var(--color-surface-2);
    --p-treeselect-border-color: var(--color-border);
    --p-treeselect-hover-border-color: var(--color-border);
    --p-treeselect-focus-border-color: #facc15;
    --p-treeselect-color: var(--color-text);
    --p-treeselect-placeholder-color: var(--color-text-muted);
    background-color: var(--color-surface-2);
    border-color: var(--color-border);
    color: var(--color-text);
}

:deep(.p-treeselect-label),
:deep(.p-treeselect-dropdown-icon) {
    color: inherit;
}
</style>
