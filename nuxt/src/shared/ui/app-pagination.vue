<template>
    <nav class="app-pagination" aria-label="Постраничная навигация">
        <ul class="app-pagination__list">
            <li class="app-pagination__slot">
                <button
                    type="button"
                    class="app-pagination__button"
                    :disabled="modelValue <= 1"
                    aria-label="Предыдущая страница"
                    @click="goTo(modelValue - 1)"
                >
                    <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                        <path d="M15.41 7.41 14 6l-6 6 6 6 1.41-1.41L10.83 12z" />
                    </svg>
                </button>
            </li>

            <li v-for="pageNumber in pages" :key="pageNumber" class="app-pagination__slot">
                <button
                    type="button"
                    class="app-pagination__button"
                    :class="{ 'is-active': pageNumber === modelValue }"
                    :aria-current="pageNumber === modelValue ? 'page' : undefined"
                    :aria-label="`Страница ${pageNumber}`"
                    @click="goTo(pageNumber)"
                >
                    {{ pageNumber }}
                </button>
            </li>

            <li class="app-pagination__slot">
                <button
                    type="button"
                    class="app-pagination__button"
                    :disabled="modelValue >= length"
                    aria-label="Следующая страница"
                    @click="goTo(modelValue + 1)"
                >
                    <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                        <path d="M8.59 16.59 10 18l6-6-6-6-1.41 1.41L13.17 12z" />
                    </svg>
                </button>
            </li>
        </ul>
    </nav>
</template>

<script setup lang="ts">
const props = defineProps<{
    modelValue: number
    length: number
}>()

const emit = defineEmits<{
    (e: 'update:modelValue', value: number): void
}>()

const pages = computed(() => Array.from({ length: props.length }, (_, index) => index + 1))

function goTo(page: number) {
    if (page < 1 || page > props.length || page === props.modelValue) return
    emit('update:modelValue', page)
}
</script>

<style scoped>
.app-pagination {
    display: flex;
    justify-content: center;
    min-width: 0;
}

.app-pagination__list {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
}

.app-pagination__slot {
    margin: 0.3rem;
}

.app-pagination__button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--color-text);
    font-size: 0.875rem;
    font-weight: 500;
    cursor: pointer;
    transition: background-color 0.2s ease, color 0.2s ease;
}

.app-pagination__button:hover:not(:disabled):not(.is-active) {
    background-color: rgba(148, 163, 184, 0.16);
}

.app-pagination__button:disabled {
    opacity: 0.38;
    cursor: default;
}

.app-pagination__button.is-active {
    background-color: rgb(24, 103, 192);
    color: #ffffff;
}
</style>
