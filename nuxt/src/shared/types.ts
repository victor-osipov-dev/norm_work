import type { IPost } from "../entities/post/post_types"

export type Categories = 'programming' | 'design' | 'video/audio' | 'texts' | 'marketing' | 'seo'
export type PostsByCategory = Record<Categories, IPost[]>

export interface IFilterPayload {
    query: string
    min_price: number
    max_price: number
    category: Categories | null
}
