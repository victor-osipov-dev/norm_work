<template>
    <svg
        xmlns="http://www.w3.org/2000/svg"
        :viewBox="`0 0 ${icon.width} ${icon.height}`"
        :style="{ width: resolvedSize, height: resolvedSize }"
        class="app-icon"
        aria-hidden="true"
        focusable="false"
        v-html="icon.body"
    ></svg>
</template>

<script setup lang="ts">
import { icons } from '~/src/shared/icons'

const props = withDefaults(defineProps<{
    name: string
    size?: string | number
}>(), {
    size: '1em',
})

const icon = computed(() => icons[props.name] ?? icons['streamline:star-1']!)
const resolvedSize = computed(() => typeof props.size === 'number' ? `${props.size}px` : props.size)
</script>

<style scoped>
.app-icon {
    display: inline-block;
    flex-shrink: 0;
}
</style>
