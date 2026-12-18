interface SitemapPost {
    id: number
}

type PostsByCategory = Record<string, SitemapPost[]>

function escapeXml(value: string) {
    return value
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&apos;')
}

export default defineEventHandler(async (event) => {
    const config = useRuntimeConfig(event)
    const siteUrl = String(config.public.siteUrl || 'http://localhost:3000').replace(/\/$/, '')
    const apiBase = String(config.public.apiBase || 'http://localhost:8000').replace(/\/$/, '')

    let postsByCategory: PostsByCategory = {}
    try {
        postsByCategory = await $fetch<PostsByCategory>(`${apiBase}/posts/by_category`, {
            headers: { Accept: 'application/json' },
            timeout: 5000,
        })
    } catch {
        postsByCategory = {}
    }

    const staticPaths = [
        '/',
        '/orders',
        '/posts/search',
        '/contacts',
        '/info/about',
        '/info/for-freelancers',
        '/info/for-clients',
        '/info/faq',
        '/info/terms',
        '/info/privacy',
    ]
    const categoryPaths = Object.keys(postsByCategory).map((category) => (
        `/categories/${category.replace(/\//g, '-')}`
    ))
    const postPaths = Object.values(postsByCategory)
        .flat()
        .map((post) => `/posts/${post.id}`)

    const paths = [...new Set([...staticPaths, ...categoryPaths, ...postPaths])]

    const entries = paths.map((path) => {
        const localizedPath = path === '/' ? '' : path
        const ruUrl = `${siteUrl}${path}`
        const enUrl = `${siteUrl}/en${localizedPath}`
        return [
            '  <url>',
            `    <loc>${escapeXml(ruUrl)}</loc>`,
            `    <xhtml:link rel="alternate" hreflang="ru" href="${escapeXml(ruUrl)}" />`,
            `    <xhtml:link rel="alternate" hreflang="en" href="${escapeXml(enUrl)}" />`,
            `    <xhtml:link rel="alternate" hreflang="x-default" href="${escapeXml(ruUrl)}" />`,
            '  </url>',
        ].join('\n')
    }).join('\n')

    const xml = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">',
        entries,
        '</urlset>',
    ].join('\n')

    setResponseHeader(event, 'content-type', 'application/xml; charset=utf-8')
    setResponseHeader(event, 'cache-control', 'public, max-age=3600')
    return xml
})
