<template>
    <button
        :type="type"
        class="app-button inline-flex items-center justify-center gap-2 rounded-lg px-4 py-2 text-sm font-semibold transition-colors cursor-pointer disabled:cursor-not-allowed disabled:opacity-60"
        :class="variantClasses[variant]"
    >
        <slot></slot>
    </button>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
    type?: 'button' | 'submit' | 'reset'
    variant?: 'primary' | 'secondary' | 'light' | 'danger'
}>(), {
    type: 'button',
    variant: 'primary',
})

const variantClasses = {
    primary: 'bg-yellow-400 text-gray-900 hover:bg-yellow-300',
    secondary: 'bg-surface-2 text-theme border border-line hover:bg-surface',
    light: 'bg-white text-gray-900 hover:bg-gray-100',
    danger: 'bg-red-600 text-white hover:bg-red-500',
}
</script>

<style lang="scss" scoped>
</style>
