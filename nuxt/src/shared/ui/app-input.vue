<template>
    <input
        v-model="model"
        :type="type"
        class="app-input rounded-md px-3 py-2 text-sm min-h-11"
    >
</template>

<script setup lang="ts">
const model = defineModel<string>()

withDefaults(defineProps<{
    type?: string
}>(), {
    type: 'text',
})
</script>
