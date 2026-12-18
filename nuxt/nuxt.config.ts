import { fileURLToPath } from 'node:url'

const siteUrl = (process.env.NUXT_PUBLIC_SITE_URL || 'http://localhost:3000').replace(/\/$/, '')

export default defineNuxtConfig({
    compatibilityDate: '2024-11-01',
    srcDir: '.',
    devtools: { enabled: false },
    modules: [
        '@nuxtjs/google-fonts',
        '@nuxtjs/tailwindcss',
        '@nuxtjs/i18n',
    ],
    css: ['~/src/shared/styles/main.css'],
    runtimeConfig: {
        public: {
            apiBase: process.env.NUXT_PUBLIC_API_BASE || 'http://localhost:8000',
            siteUrl,
        },
    },
    app: {
        head: {
            title: 'Простая фриланс биржа',
            titleTemplate: '%s — NormWork',
            htmlAttrs: {
                lang: 'ru',
            },
            meta: [
                {
                    name: 'description',
                    content: 'NormWork — простая фриланс биржа: найдите исполнителя для задачи или разместите собственное объявление — быстро и без лишних сложностей.',
                },
                { name: 'theme-color', content: '#111827' },
                { property: 'og:site_name', content: 'NormWork' },
                { property: 'og:type', content: 'website' },
                { name: 'twitter:card', content: 'summary_large_image' },
            ],
            link: [
                { rel: 'icon', type: 'image/x-icon', href: '/favicon.ico' },
            ],
        },
    },
    components: [
        {
            path: '~/src/shared/ui',
            pathPrefix: false,
        },
        {
            path: '~/src/widgets',
            pathPrefix: false,
        },
        {
            path: '~/src/features',
            pathPrefix: false,
        },
        {
            path: '~/src/entities',
            pathPrefix: false,
        },
    ],
    alias: {
        '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
    googleFonts: {
        download: true,
        families: {
            'Open Sans': true,
            'Montserrat': true,
        },
    },
    i18n: {
        strategy: 'prefix_and_default',
        defaultLocale: 'ru',
        locales: [
            { code: 'en', language: 'en', file: 'en-US.ts' },
            { code: 'ru', language: 'ru', file: 'ru-RU.ts' },
        ],
        lazy: true,
        restructureDir: './src/app/i18n',
        baseUrl: siteUrl,
    },
    dir: {
        pages: './src/pages',
        layouts: './src/app/layouts',
    },
})
