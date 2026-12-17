import Aura from '@primeuix/themes/aura';

export default defineNuxtConfig({
    compatibilityDate: '2024-11-01',
    srcDir: '.',
    devtools: { enabled: true },
    modules: [
      '@vueuse/nuxt',
      '@nuxtjs/google-fonts',
      '@nuxtjs/tailwindcss',
      'vuetify-nuxt-module',
      '@nuxtjs/i18n',
      '@primevue/nuxt-module',
      '@nuxt/icon',
      '@nuxtjs/color-mode'
    ],
    runtimeConfig: {
        public: {
            apiBase: process.env.NUXT_PUBLIC_API_BASE || 'http://localhost:8000'
        }
    },
    components: [
        {
            path: '~/src',
            pathPrefix: false,
        },
    ],
    alias: {
        "@": '../src'
    },
    googleFonts: {
        download: true,
        families: {
            'Open Sans': true,
            'Montserrat': true,
        }
    },
    i18n: {
        strategy: 'prefix_and_default',
        defaultLocale: 'ru',
        locales: [
            { code: 'en', language: 'en-US', file: 'en-US.ts' },
            { code: 'ru', language: 'ru-RU', file: 'ru-RU.ts' }
        ],
        lazy: true,
        restructureDir: './src/app/i18n',
        baseUrl: 'http://localhost:3000',
        bundle: {
            optimizeTranslationDirective: false,
        },
    },
    dir: {
        pages: './src/pages',
        layouts: './src/app/layouts'
    },
    primevue: {
        autoImport: false,
        options: {
            theme: {
                preset: Aura,
                options: {
                    // darkModeSelector: false
                }
            },
        },
    },
    vuetify: {
        moduleOptions: {
            styles: {
                configFile: './src/shared/styles/settings.scss'
            }
        },
        vuetifyOptions: {
            theme: {
                defaultTheme: 'light',
            },
        }
    },
    $development: {
        vite: { 
            server: {
                watch: {
                    usePolling: true,
                    interval: 300 // ms
                }
            }
        },
    }
})