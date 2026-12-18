<template>
    <div
        class="app-rating"
        :class="{ 'is-readonly': readonly }"
        :role="readonly ? 'img' : 'radiogroup'"
        :aria-label="ariaLabel"
    >
        <template v-if="readonly">
            <AppIcon v-for="star in stars" :key="star" :name="starName(star)" class="app-rating__icon" :class="starClass(star)" />
        </template>

        <template v-else>
            <button
                v-for="star in stars"
                :key="star"
                type="button"
                class="app-rating__option"
                role="radio"
                :aria-checked="modelValue === star"
                :aria-label="`Оценка ${star} из 5`"
                @click="select(star)"
                @mouseenter="hover = star"
                @mouseleave="hover = 0"
            >
                <AppIcon :name="starName(star, displayValue)" class="app-rating__icon" :class="starClass(star, displayValue)" />
            </button>
        </template>
    </div>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
    modelValue?: number
    readonly?: boolean
    ariaLabel?: string
}>(), {
    modelValue: 0,
    readonly: false,
    ariaLabel: 'Оценка',
})

const emit = defineEmits<{
    (e: 'update:modelValue', value: number): void
}>()

const stars = [1, 2, 3, 4, 5]
const hover = ref(0)
const displayValue = computed(() => props.readonly ? props.modelValue : (hover.value || props.modelValue))

function starName(star: number, value = props.modelValue) {
    return star <= value ? 'streamline:star-1-solid' : 'streamline:star-1'
}

function starClass(star: number, value = props.modelValue) {
    return star <= value ? 'text-yellow-400' : 'text-gray-400'
}

function select(value: number) {
    emit('update:modelValue', value)
}
</script>

<style scoped>
.app-rating {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 1rem;
    line-height: 1;
}

.app-rating__option {
    display: inline-flex;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    cursor: pointer;
}

.app-rating__icon {
    cursor: inherit;
}

.app-rating.is-readonly .app-rating__icon {
    cursor: auto;
}
</style>
