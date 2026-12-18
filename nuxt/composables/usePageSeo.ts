import { toValue, type MaybeRefOrGetter } from 'vue'

interface PageSeoOptions {
    title: MaybeRefOrGetter<string>
    description: MaybeRefOrGetter<string>
    path?: MaybeRefOrGetter<string>
    image?: MaybeRefOrGetter<string | null | undefined>
    type?: 'website' | 'article'
    noindex?: boolean
}

export function usePageSeo(options: PageSeoOptions) {
    const config = useRuntimeConfig()
    const route = useRoute()
    const siteUrl = String(config.public.siteUrl || 'http://localhost:3000').replace(/\/$/, '')

    const canonical = computed(() => {
        const path = options.path === undefined ? route.path : toValue(options.path)
        const normalized = path === '/' ? '/' : path.replace(/\/+$/, '')
        return `${siteUrl}${normalized.startsWith('/') ? normalized : `/${normalized}`}`
    })

    const imageUrl = computed(() => {
        const image = toValue(options.image)
        if (!image) return undefined
        if (/^https?:\/\//.test(image)) return image
        return `${siteUrl}${image.startsWith('/') ? image : `/${image}`}`
    })

    useSeoMeta({
        title: () => toValue(options.title),
        description: () => toValue(options.description),
        ogTitle: () => toValue(options.title),
        ogDescription: () => toValue(options.description),
        ogType: options.type ?? 'website',
        ogUrl: canonical,
        ogImage: imageUrl,
        twitterCard: 'summary_large_image',
        twitterTitle: () => toValue(options.title),
        twitterDescription: () => toValue(options.description),
        twitterImage: imageUrl,
        robots: options.noindex ? 'noindex, nofollow' : 'index, follow',
    })

    useHead({
        link: [{ rel: 'canonical', href: canonical }],
    })

    return { canonical, siteUrl }
}

export function useJsonLd(data: MaybeRefOrGetter<Record<string, unknown>>) {
    useHead(() => ({
        script: [
            {
                type: 'application/ld+json',
                innerHTML: JSON.stringify(toValue(data)).replace(/</g, '\\u003c'),
            },
        ],
    }))
}
