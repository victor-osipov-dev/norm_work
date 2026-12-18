<template>
    <div
        ref="rootEl"
        class="range-slider"
        @pointerdown="onTrackPointerDown"
    >
        <div class="range-slider__track">
            <div class="range-slider__fill" :style="fillStyle"></div>
        </div>

        <div
            v-for="index in thumbIndexes"
            :key="index"
            class="range-slider__thumb"
            :style="thumbStyle(index)"
            role="slider"
            tabindex="0"
            :aria-label="index === 0 ? 'Минимум' : 'Максимум'"
            :aria-valuemin="index === 0 ? min : modelValue[0]"
            :aria-valuemax="index === 0 ? modelValue[1] : max"
            :aria-valuenow="modelValue[index] ?? min"
            aria-orientation="horizontal"
            @pointerdown.stop="startDrag(index, $event)"
            @keydown="onKeydown(index, $event)"
        ></div>
    </div>
</template>

<script setup lang="ts">
type ThumbIndex = 0 | 1

const props = withDefaults(defineProps<{
    modelValue: [number, number]
    min?: number
    max?: number
    step?: number
}>(), {
    min: 0,
    max: 100_000,
    step: 1000,
})

const emit = defineEmits<{
    (e: 'update:modelValue', value: [number, number]): void
}>()

const thumbIndexes: ThumbIndex[] = [0, 1]
const rootEl = ref<HTMLElement | null>(null)
let dragIndex: ThumbIndex | null = null

function position(value: number) {
    const range = props.max - props.min
    if (range <= 0) return 0
    return ((value - props.min) / range) * 100
}

const fillStyle = computed(() => {
    const start = Math.min(100, Math.max(0, position(props.modelValue[0])))
    const end = Math.min(100, Math.max(0, position(props.modelValue[1])))
    return {
        left: `${start}%`,
        width: `${Math.max(0, end - start)}%`,
    }
})

function thumbStyle(index: ThumbIndex) {
    return {
        left: `${position(props.modelValue[index])}%`,
    }
}

function clampValue(value: number) {
    const stepped = Math.round((value - props.min) / props.step) * props.step + props.min
    return Math.min(props.max, Math.max(props.min, stepped))
}

function setValue(index: ThumbIndex, value: number): ThumbIndex {
    const next = clampValue(value)
    const current = props.modelValue
    let updated: [number, number]
    let activeIndex = index

    if (index === 0) {
        if (next > current[1]) {
            updated = [current[1], next]
            activeIndex = 1
        } else {
            updated = [next, current[1]]
        }
    } else if (next < current[0]) {
        updated = [next, current[0]]
        activeIndex = 0
    } else {
        updated = [current[0], next]
    }

    if (updated[0] !== current[0] || updated[1] !== current[1]) {
        emit('update:modelValue', updated)
    }

    return activeIndex
}

function valueFromPointer(event: PointerEvent) {
    const rect = rootEl.value?.getBoundingClientRect()
    if (!rect || rect.width === 0) return props.min
    const ratio = Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width))
    return props.min + ratio * (props.max - props.min)
}

function removeListeners() {
    window.removeEventListener('pointermove', onPointerMove)
    window.removeEventListener('pointerup', stopDrag)
}

function onPointerMove(event: PointerEvent) {
    if (dragIndex === null) return
    dragIndex = setValue(dragIndex, valueFromPointer(event))
}

function stopDrag() {
    dragIndex = null
    removeListeners()
}

function startDrag(index: ThumbIndex, event: PointerEvent) {
    if (event.button !== 0 && event.pointerType === 'mouse') return
    event.preventDefault()
    ;(event.currentTarget as HTMLElement | null)?.focus()
    dragIndex = index
    window.addEventListener('pointermove', onPointerMove)
    window.addEventListener('pointerup', stopDrag)
}

function onTrackPointerDown(event: PointerEvent) {
    if (event.button !== 0 && event.pointerType === 'mouse') return
    const value = valueFromPointer(event)
    const [start, end] = props.modelValue
    const index: ThumbIndex = Math.abs(value - start) <= Math.abs(value - end) ? 0 : 1
    dragIndex = setValue(index, value)
    window.addEventListener('pointermove', onPointerMove)
    window.addEventListener('pointerup', stopDrag)
}

function onKeydown(index: ThumbIndex, event: KeyboardEvent) {
    const current = props.modelValue[index]
    let next: number | null = null

    switch (event.key) {
        case 'ArrowRight':
        case 'ArrowUp':
            next = current + props.step
            break
        case 'ArrowLeft':
        case 'ArrowDown':
            next = current - props.step
            break
        case 'Home':
            next = props.min
            break
        case 'End':
            next = props.max
            break
    }

    if (next === null) return
    event.preventDefault()
    const activeIndex = setValue(index, next)
    if (activeIndex !== index) {
        nextTick(() => {
            rootEl.value?.querySelectorAll<HTMLElement>('.range-slider__thumb')[activeIndex]?.focus()
        })
    }
}

onBeforeUnmount(removeListeners)
</script>

<style scoped>
.range-slider {
    position: relative;
    width: 100%;
    height: 32px;
    touch-action: none;
    cursor: pointer;
}

.range-slider__track {
    position: absolute;
    top: 50%;
    right: 0;
    left: 0;
    height: 6px;
    border-radius: 6px;
    background-color: rgba(66, 66, 66, 0.38);
    transform: translateY(-50%);
    pointer-events: none;
}

.range-slider__fill {
    position: absolute;
    top: 0;
    height: 6px;
    border-radius: 6px;
    background-color: rgb(66, 66, 66);
}

.range-slider__thumb {
    position: absolute;
    top: 50%;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background-color: rgb(66, 66, 66);
    transform: translate(-50%, -50%);
    cursor: pointer;
    outline: none;
}

.range-slider__thumb:focus-visible {
    box-shadow: 0 0 0 3px rgba(250, 204, 21, 0.35);
}
</style>
