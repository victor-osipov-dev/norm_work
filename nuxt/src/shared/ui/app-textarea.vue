<template>
    <div class="app-textarea-field">
        <textarea
            ref="textareaEl"
            class="app-textarea"
            :value="modelValue"
            :rows="rows"
            :aria-label="label"
            @input="onInput"
        ></textarea>
        <span class="app-textarea-label" aria-hidden="true">{{ label }}</span>
    </div>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
    modelValue?: string
    label: string
    rows?: number
}>(), {
    modelValue: '',
    rows: 3,
})

const emit = defineEmits<{
    (e: 'update:modelValue', value: string): void
}>()

const textareaEl = ref<HTMLTextAreaElement | null>(null)

function resize() {
    const element = textareaEl.value
    if (!element) return
    element.style.height = 'auto'
    element.style.height = `${element.scrollHeight}px`
}

function onInput(event: Event) {
    const target = event.target as HTMLTextAreaElement
    emit('update:modelValue', target.value)
    resize()
}

watch(() => props.modelValue, () => nextTick(resize))
onMounted(resize)

defineExpose({
    focus: () => textareaEl.value?.focus(),
})
</script>

<style scoped>
.app-textarea-field {
    position: relative;
    width: 100%;
}

.app-textarea {
    display: block;
    width: 100%;
    min-height: 104px;
    padding: 24px 12px 8px;
    color: var(--color-text);
    background-color: var(--color-surface-2);
    border: 0.8px solid var(--color-border);
    border-radius: 6px;
    font-size: 16px;
    line-height: 24px;
    resize: none;
    overflow: hidden;
    outline: none;
    transition: border-color 0.15s ease;
}

.app-textarea:focus {
    border-color: #facc15;
}

.app-textarea-label {
    position: absolute;
    top: 8px;
    left: 12px;
    font-size: 16px;
    line-height: 16px;
    color: #a1a1aa;
    pointer-events: none;
}
</style>
