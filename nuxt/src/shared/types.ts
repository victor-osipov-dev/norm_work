import type { IPost } from '../entities/post/post_types'
import type { IOrder } from '../entities/order/order_types'

export type Categories = 'programming' | 'design' | 'video/audio' | 'texts' | 'marketing' | 'seo'
export type PostsByCategory = Record<Categories, IPost[]>

export interface IFilterPayload {
    query: string
    min_price: number
    max_price: number
    categories: Categories[]
}

export interface IOrdersResponse {
    items: IOrder[]
    total: number
    page: number
    per_page: number
    pages: number
}

export const categoryKeys: Categories[] = ['programming', 'design', 'video/audio', 'texts', 'marketing', 'seo']

export function isCategory(value: unknown): value is Categories {
    return typeof value === 'string' && categoryKeys.includes(value as Categories)
}

export function normalizeCategories(value: unknown): Categories[] {
    const rawValues = Array.isArray(value) ? value : [value]
    const result: Categories[] = []

    for (const raw of rawValues) {
        if (typeof raw !== 'string') continue
        for (const part of raw.split(',')) {
            const candidate = part.trim()
            if (isCategory(candidate) && !result.includes(candidate)) {
                result.push(candidate)
            }
        }
    }

    return result
}

export function serializeCategories(categories: Categories[]) {
    return categories.join(',')
}

export function categorySlug(category: Categories) {
    return category.replace(/\//g, '-')
}

export function categoryFromSlug(slug: unknown): Categories | null {
    if (typeof slug !== 'string') return null
    return categoryKeys.find((category) => categorySlug(category) === slug) ?? null
}
