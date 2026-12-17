function readCookie(name: string): string {
    if (!import.meta.client) return ''
    const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    const match = document.cookie.match(new RegExp(`(?:^|; )${escaped}=([^;]*)`))
    return match ? decodeURIComponent(match[1] ?? '') : ''
}

export default defineNuxtPlugin(async () => {
    const config = useRuntimeConfig()

    if (import.meta.client && !readCookie('XSRF-TOKEN')) {
        try {
            await $fetch(config.public.apiBase + '/', { credentials: 'include' })
        } catch {
            // ignore, request headers will still be built for the next calls
        }
    }

    const api = $fetch.create({
        baseURL: config.public.apiBase,
        credentials: 'include',
        headers: {
            Accept: 'application/json',
            ...(import.meta.server ? useRequestHeaders(['cookie']) : {}),
        },
        onRequest({ options }) {
            if (!import.meta.client) return
            const method = (options.method ?? 'GET').toString().toUpperCase()
            if (['GET', 'HEAD', 'OPTIONS'].includes(method)) return
            const token = readCookie('XSRF-TOKEN')
            if (!token) return
            const headers = new Headers(options.headers as HeadersInit)
            headers.set('X-XSRF-TOKEN', token)
            options.headers = headers
        },
    })

    return {
        provide: {
            api,
        },
    }
})
