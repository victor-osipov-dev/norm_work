export default defineEventHandler((event) => {
    const config = useRuntimeConfig(event)
    const siteUrl = String(config.public.siteUrl || 'http://localhost:3000').replace(/\/$/, '')

    setResponseHeader(event, 'content-type', 'text/plain; charset=utf-8')
    setResponseHeader(event, 'cache-control', 'public, max-age=3600')

    return [
        'User-agent: *',
        'Allow: /',
        'Disallow: /profile',
        'Disallow: /signin',
        'Disallow: /signup',
        'Disallow: /posts/new',
        'Disallow: /en/profile',
        'Disallow: /en/signin',
        'Disallow: /en/signup',
        'Disallow: /en/posts/new',
        '',
        `Sitemap: ${siteUrl}/sitemap.xml`,
        '',
    ].join('\n')
})
