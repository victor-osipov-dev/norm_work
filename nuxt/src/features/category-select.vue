<template>
    <div ref="rootEl" class="category-select" :class="{ 'is-open': open }" @click.stop>
        <div
            class="category-select__control"
            role="button"
            tabindex="0"
            aria-haspopup="tree"
            :aria-expanded="open"
            :aria-label="label"
            @click="open = !open"
            @keydown.enter.prevent="open = !open"
            @keydown.space.prevent="open = !open"
        >
            <span class="category-select__label" :class="{ 'is-float': open || !!displayLabel }">
                {{ label }}
            </span>
            <span v-if="displayLabel" class="category-select__value" :title="displayLabel">{{ displayLabel }}</span>

            <span class="category-select__icons">
                <button
                    v-if="hasSelection"
                    type="button"
                    class="category-select__clear"
                    aria-label="Очистить категории"
                    @click.stop="clear"
                >
                    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" aria-hidden="true">
                        <path d="M4.5 4.5l9 9m0-9l-9 9" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
                    </svg>
                </button>
                <svg
                    class="category-select__chevron"
                    width="14"
                    height="14"
                    viewBox="0 0 14 14"
                    fill="none"
                    aria-hidden="true"
                >
                    <path :d="chevronDownPath" fill="currentColor" />
                </svg>
            </span>
        </div>

        <div v-if="open" class="category-select__panel" role="tree" aria-label="Категории" aria-multiselectable="true">
            <div class="category-select__filter">
                <input
                    v-model="filter"
                    type="text"
                    class="category-select__filter-input"
                    aria-label="Поиск по категориям"
                    autocomplete="off"
                >
                <svg class="category-select__filter-icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                    <circle cx="7" cy="7" r="4.5" stroke="currentColor" stroke-width="1.4" />
                    <path d="M10.5 10.5 14 14" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
                </svg>
            </div>

            <ul class="category-select__tree" role="group">
                <li
                    v-for="item in visibleNodes"
                    :key="item.node.key"
                    class="category-select__node"
                    role="treeitem"
                    :aria-expanded="item.hasChildren ? item.expanded : undefined"
                    :aria-selected="item.state !== 'unchecked'"
                    :style="{ paddingLeft: `${8 + item.depth * 16}px` }"
                >
                    <button
                        v-if="item.hasChildren"
                        type="button"
                        class="category-select__toggle"
                        tabindex="-1"
                        :aria-label="item.expanded ? 'Свернуть' : 'Развернуть'"
                        @click="toggleExpanded(item.node.key)"
                    >
                        <svg
                            class="category-select__toggle-icon"
                            :class="{ 'is-rotated': item.expanded }"
                            width="14"
                            height="14"
                            viewBox="0 0 14 14"
                            fill="none"
                            aria-hidden="true"
                        >
                            <path :d="chevronRightPath" fill="currentColor" />
                        </svg>
                    </button>
                    <span v-else class="category-select__toggle-spacer" aria-hidden="true"></span>

                    <button
                        type="button"
                        class="category-select__checkbox"
                        :class="{
                            'is-checked': item.state === 'checked',
                            'is-indeterminate': item.state === 'indeterminate',
                        }"
                        role="checkbox"
                        :aria-checked="ariaChecked(item.state)"
                        :aria-label="item.node.label"
                        @click="toggleNode(item.node)"
                    >
                        <svg
                            v-if="item.state === 'checked'"
                            width="14"
                            height="14"
                            viewBox="0 0 14 14"
                            fill="none"
                            aria-hidden="true"
                        >
                            <path d="M2.8 7.4 5.6 10.2 11.2 4.2" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
                        </svg>
                        <svg
                            v-else-if="item.state === 'indeterminate'"
                            width="14"
                            height="14"
                            viewBox="0 0 14 14"
                            fill="none"
                            aria-hidden="true"
                        >
                            <path d="M3.2 7h7.6" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
                        </svg>
                    </button>

                    <span class="category-select__node-label" @click="toggleNode(item.node)">
                        {{ item.node.label }}
                    </span>
                </li>
            </ul>
        </div>
    </div>
</template>

<script setup lang="ts">
import { subcategories, type CategoryNode } from '../shared/consts'
import type { Categories } from '../shared/types'

type NodeState = 'checked' | 'indeterminate' | 'unchecked'

interface FlatNode {
    node: CategoryNode
    depth: number
    hasChildren: boolean
    expanded: boolean
    state: NodeState
}

const props = withDefaults(defineProps<{
    modelValue: Categories[]
    label?: string
}>(), {
    label: 'Категория',
})

const emit = defineEmits<{
    (e: 'update:modelValue', value: Categories[]): void
}>()

const chevronDownPath = 'M7.01744 10.398C6.91269 10.3985 6.8089 10.378 6.71215 10.3379C6.61541 10.2977 6.52766 10.2386 6.45405 10.1641L1.13907 4.84913C1.03306 4.69404 0.985221 4.5065 1.00399 4.31958C1.02276 4.13266 1.10693 3.95838 1.24166 3.82747C1.37639 3.69655 1.55301 3.61742 1.74039 3.60402C1.92777 3.59062 2.11386 3.64382 2.26584 3.75424L7.01744 8.47394L11.769 3.75424C11.9189 3.65709 12.097 3.61306 12.2748 3.62921C12.4527 3.64535 12.6199 3.72073 12.7498 3.84328C12.8797 3.96582 12.9647 4.12842 12.9912 4.30502C13.0177 4.48162 12.9841 4.662 12.8958 4.81724L7.58083 10.1322C7.50996 10.2125 7.42344 10.2775 7.32656 10.3232C7.22968 10.3689 7.12449 10.3944 7.01744 10.398Z'
const chevronRightPath = 'M4.38708 13C4.28408 13.0005 4.18203 12.9804 4.08691 12.9409C3.99178 12.9014 3.9055 12.8433 3.83313 12.7701C3.68634 12.6231 3.60388 12.4238 3.60388 12.2161C3.60388 12.0084 3.68634 11.8091 3.83313 11.6622L8.50507 6.99022L3.83313 2.31827C3.69467 2.16968 3.61928 1.97313 3.62287 1.77005C3.62645 1.56698 3.70872 1.37322 3.85234 1.22959C3.99596 1.08597 4.18972 1.00371 4.3928 1.00012C4.59588 0.996539 4.79242 1.07192 4.94102 1.21039L10.1669 6.43628C10.3137 6.58325 10.3962 6.78249 10.3962 6.99022C10.3962 7.19795 10.3137 7.39718 10.1669 7.54416L4.94102 12.7701C4.86865 12.8433 4.78237 12.9014 4.68724 12.9409C4.59212 12.9804 4.49007 13.0005 4.38708 13Z'

const rootEl = ref<HTMLElement | null>(null)
const open = ref(false)
const filter = ref('')
const expanded = ref<Record<string, boolean>>({})
const selectedKeys = ref<Set<string>>(new Set())

function subtreeKeys(node: CategoryNode): string[] {
    return [
        node.key,
        ...(node.children ?? []).flatMap((child) => subtreeKeys(child)),
    ]
}

function subtreeHasSelection(node: CategoryNode, keys: Set<string>) {
    return subtreeKeys(node).some((key) => keys.has(key))
}

function nodeState(node: CategoryNode, keys = selectedKeys.value): NodeState {
    const keysInSubtree = subtreeKeys(node)
    const selectedCount = keysInSubtree.filter((key) => keys.has(key)).length
    if (selectedCount === 0) return 'unchecked'
    return selectedCount === keysInSubtree.length ? 'checked' : 'indeterminate'
}

function collectCategories(keys: Set<string>): Categories[] {
    return subcategories
        .filter((root) => subtreeHasSelection(root, keys))
        .map((root) => root.key as Categories)
}

const selectedCategories = computed(() => collectCategories(selectedKeys.value))
const hasSelection = computed(() => selectedKeys.value.size > 0)

function collectLabels(nodes: CategoryNode[], keys: Set<string>): string[] {
    const labels: string[] = []

    for (const node of nodes) {
        if (!subtreeHasSelection(node, keys)) continue

        if (nodeState(node, keys) === 'checked') {
            labels.push(node.label)
        } else if (node.children?.length) {
            labels.push(...collectLabels(node.children, keys))
        } else if (keys.has(node.key)) {
            labels.push(node.label)
        }
    }

    return labels
}

const displayLabel = computed(() => collectLabels(subcategories, selectedKeys.value).join(', '))

const visibleNodes = computed<FlatNode[]>(() => {
    const term = filter.value.trim().toLowerCase()

    const hasMatch = (nodes: CategoryNode[]): boolean => nodes.some((node) => {
        const selfMatches = node.label.toLowerCase().includes(term)
        return selfMatches || (node.children?.length ? hasMatch(node.children) : false)
    })

    const result: FlatNode[] = []
    const walk = (nodes: CategoryNode[], depth: number) => {
        for (const node of nodes) {
            const children = node.children ?? []
            const selfMatches = !term || node.label.toLowerCase().includes(term)
            const descendantMatches = term ? hasMatch(children) : false
            if (!selfMatches && !descendantMatches) continue

            const isExpanded = term ? true : !!expanded.value[node.key]
            result.push({
                node,
                depth,
                hasChildren: children.length > 0,
                expanded: isExpanded,
                state: nodeState(node),
            })

            if (isExpanded && children.length) {
                walk(children, depth + 1)
            }
        }
    }

    walk(subcategories, 0)
    return result
})

watch(() => props.modelValue, (value) => {
    const incoming = new Set(value)
    const current = new Set(selectedCategories.value)
    if (incoming.size === current.size && [...incoming].every((category) => current.has(category))) {
        return
    }

    const next = new Set<string>()
    for (const category of value) {
        const root = subcategories.find((node) => node.key === category)
        if (!root) continue
        for (const key of subtreeKeys(root)) next.add(key)
    }
    selectedKeys.value = next
}, { immediate: true, deep: true })

function toggleExpanded(key: string) {
    expanded.value = {
        ...expanded.value,
        [key]: !expanded.value[key],
    }
}

function toggleNode(node: CategoryNode) {
    const keys = subtreeKeys(node)
    const next = new Set(selectedKeys.value)
    const shouldCheck = !keys.every((key) => next.has(key))

    for (const key of keys) {
        if (shouldCheck) next.add(key)
        else next.delete(key)
    }

    selectedKeys.value = next

    if (shouldCheck && node.children?.length) {
        expanded.value = {
            ...expanded.value,
            [node.key]: true,
        }
    }

    emit('update:modelValue', collectCategories(next))
}

function ariaChecked(state: NodeState) {
    if (state === 'checked') return 'true'
    if (state === 'indeterminate') return 'mixed'
    return 'false'
}

function clear() {
    selectedKeys.value = new Set()
    emit('update:modelValue', [])
}

function onDocumentClick(event: MouseEvent) {
    if (!open.value) return
    const path = event.composedPath()
    if (rootEl.value && !path.includes(rootEl.value)) {
        open.value = false
    }
}

function onDocumentKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') open.value = false
}

onMounted(() => {
    document.addEventListener('click', onDocumentClick)
    document.addEventListener('keydown', onDocumentKeydown)
})

onBeforeUnmount(() => {
    document.removeEventListener('click', onDocumentClick)
    document.removeEventListener('keydown', onDocumentKeydown)
})
</script>

<style scoped>
.category-select {
    position: relative;
    width: 100%;
}

.category-select__control {
    position: relative;
    display: block;
    width: 100%;
    height: 57.6px;
    padding: 0;
    text-align: left;
    color: var(--color-text);
    background-color: var(--color-surface-2);
    border: 0.8px solid var(--color-border);
    border-radius: 6px;
    cursor: pointer;
    outline: none;
    transition: border-color 0.15s ease;
}

.category-select__control:focus-visible {
    border-color: #facc15;
}

.category-select__label {
    position: absolute;
    top: 50%;
    left: 12px;
    font-size: 16px;
    font-weight: 500;
    line-height: 16px;
    color: #a1a1aa;
    transform: translateY(-50%);
    pointer-events: none;
    transition: top 0.15s ease, font-size 0.15s ease, transform 0.15s ease, color 0.15s ease;
}

.category-select__label.is-float {
    top: 8px;
    font-size: 12px;
    color: var(--color-text-muted);
    transform: none;
}

.category-select__value {
    position: absolute;
    top: 28px;
    right: 76px;
    left: 12px;
    overflow: hidden;
    font-size: 16px;
    line-height: 22px;
    color: var(--color-text);
    text-overflow: ellipsis;
    white-space: nowrap;
}

.category-select__icons {
    position: absolute;
    top: 0;
    right: 12px;
    bottom: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    color: #a1a1aa;
}

.category-select__clear {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    padding: 0;
    color: inherit;
    background: transparent;
    border: 0;
    cursor: pointer;
}

.category-select__clear:hover {
    color: #ffffff;
}

.category-select__chevron {
    flex-shrink: 0;
}

.category-select__toggle-icon {
    transition: transform 0.15s ease;
}

.category-select__toggle-icon.is-rotated {
    transform: rotate(90deg);
}

.category-select__panel {
    position: absolute;
    top: calc(100% + 2px);
    right: 0;
    left: 0;
    z-index: 50;
    max-height: 20rem;
    padding: 4px;
    overflow-y: auto;
    color: #ffffff;
    background-color: #18181b;
    border: 0.8px solid #3f3f46;
    border-radius: 6px;
    box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -2px rgba(0, 0, 0, 0.1);
}

.category-select__filter {
    position: relative;
}

.category-select__filter-input {
    display: block;
    width: 100%;
    height: 41.6px;
    padding: 8px 40px 8px 12px;
    color: var(--color-text);
    background-color: var(--color-surface-2);
    border: 0.8px solid var(--color-border);
    border-radius: 6px;
    font-size: 16px;
    outline: none;
}

.category-select__filter-input::placeholder {
    color: var(--color-text-muted);
}

.category-select__filter-input:focus {
    border-color: #facc15;
}

.category-select__filter-icon {
    position: absolute;
    top: 50%;
    right: 12px;
    color: #a1a1aa;
    transform: translateY(-50%);
    pointer-events: none;
}

.category-select__tree {
    margin: 0;
    padding: 10px 0;
    list-style: none;
}

.category-select__node {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 36px;
    padding: 4px 8px;
    border-radius: 6px;
    font-size: 16px;
    line-height: 24px;
    color: #ffffff;
}

.category-select__node:hover {
    background-color: rgba(255, 255, 255, 0.05);
}

.category-select__toggle,
.category-select__toggle-spacer {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    flex-shrink: 0;
    padding: 0;
    color: #a1a1aa;
    background: transparent;
    border: 0;
}

.category-select__toggle {
    cursor: pointer;
}

.category-select__checkbox {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    flex-shrink: 0;
    padding: 0;
    color: #ffffff;
    background-color: var(--color-surface-2);
    border: 0.8px solid var(--color-border);
    border-radius: 4px;
    box-shadow: 0 1px 2px rgba(18, 18, 23, 0.05);
    cursor: pointer;
}

.category-select__checkbox.is-checked,
.category-select__checkbox.is-indeterminate {
    background-color: rgb(52, 211, 153);
    border-color: rgb(52, 211, 153);
}

.category-select__node-label {
    flex: 1 1 auto;
    cursor: pointer;
    user-select: none;
}
</style>
