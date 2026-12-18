<template>
    <div class="flex-grow flex flex-col justify-end">

        <div class="bg-gray-900 text-white mt-6">
            <div class="container mx-auto flex flex-col-reverse md:flex-row gap-4 justify-between md:px-2 md:py-4">
                <nav class="flex-col md:flex-row gap-5 text-sm md:gap-20 hidden md:flex">
                    <div v-for="nav in navList" :key="nav.title" class="flex flex-col gap-1">
                        <h3 class="text-lg">{{ nav.title }}</h3>

                        <div v-for="link in nav.links" :key="link.name">
                            <NuxtLinkLocale :to="link.to" class="transition-colors hover:text-yellow-400">{{ link.name }}</NuxtLinkLocale>
                        </div>
                    </div>
                </nav>

                <div class="md:hidden">
                    <div class="footer-accordion">
                        <div
                            v-for="(nav, index) in navList"
                            :key="nav.title"
                            class="footer-accordion__panel"
                            :class="{ 'is-active': openIndex === index }"
                        >
                            <button
                                type="button"
                                class="footer-accordion__title"
                                :aria-expanded="openIndex === index"
                                @click="toggle(index)"
                            >
                                {{ nav.title }}
                                <span class="footer-accordion__icon" :class="{ 'is-open': openIndex === index }">
                                    <svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                        <path d="M7.41 8.59 12 13.17l4.59-4.58L18 10l-6 6-6-6z" />
                                    </svg>
                                </span>
                            </button>
                            <div v-show="openIndex === index" class="footer-accordion__text">
                                <div class="footer-accordion__wrapper">
                                    <div v-for="link in nav.links" :key="link.name">
                                        <NuxtLinkLocale :to="link.to" class="transition-colors hover:text-yellow-400">{{ link.name }}</NuxtLinkLocale>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <NuxtLinkLocale :to="{ name: 'home' }" class="logo text-yellow-400 pt-4 pl-2 md:!p-0">
                    NormWork
                </NuxtLinkLocale>
            </div>
        </div>

    </div>
</template>

<script setup lang="ts">
const navList = [
    {
        title: 'О сервисе',
        links: [
            { name: 'О нас', to: { name: 'info', params: { slug: 'about' } } },
            { name: 'Для фрилансеров', to: { name: 'info', params: { slug: 'for-freelancers' } } },
            { name: 'Для клиентов', to: { name: 'info', params: { slug: 'for-clients' } } },
        ],
    },
    {
        title: 'Общее',
        links: [
            { name: 'Ответы на вопросы', to: { name: 'info', params: { slug: 'faq' } } },
            { name: 'Пользовательское соглашение', to: { name: 'info', params: { slug: 'terms' } } },
            { name: 'Политика конфиденциальности', to: { name: 'info', params: { slug: 'privacy' } } },
        ],
    },
    {
        title: 'Контакты',
        links: [
            { name: 'Написать нам', to: { name: 'contacts' } },
            { name: 'Техподдержка', to: { name: 'contacts', hash: '#support' } },
        ],
    },
]

const openIndex = ref<number | null>(null)

function toggle(index: number) {
    openIndex.value = openIndex.value === index ? null : index
}
</script>

<style scoped>
.footer-accordion {
    position: relative;
    z-index: 1;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    width: 100%;
    border-radius: 4px;
}

.footer-accordion__panel {
    position: relative;
    flex: 1 0 100%;
    max-width: 100%;
    border-radius: 4px;
    transition: margin-top 0.3s cubic-bezier(0.4, 0, 0.2, 1);
}

.footer-accordion__panel:not(:first-child)::after {
    position: absolute;
    top: 0;
    right: 0;
    left: 0;
    content: '';
    border-top: thin solid rgba(255, 255, 255, 0.12);
    transition: opacity 0.3s cubic-bezier(0.4, 0, 0.2, 1);
}

.footer-accordion__panel.is-active:not(:first-child),
.footer-accordion__panel.is-active + .footer-accordion__panel {
    margin-top: 16px;
}

.footer-accordion__panel.is-active:not(:first-child)::after,
.footer-accordion__panel.is-active + .footer-accordion__panel::after {
    opacity: 0;
}

.footer-accordion__title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    min-height: 48px;
    padding: 0 8px;
    color: #ffffff;
    font-size: 16px;
    font-weight: 400;
    line-height: 24px;
    text-align: start;
    background-color: transparent;
    border: 0;
    border-radius: inherit;
    cursor: pointer;
    transition: min-height 0.3s cubic-bezier(0.4, 0, 0.2, 1);
}

.footer-accordion__panel.is-active .footer-accordion__title {
    min-height: 64px;
}

.footer-accordion__icon {
    display: inline-flex;
    transition: transform 0.3s cubic-bezier(0.4, 0, 0.2, 1);
}

.footer-accordion__icon.is-open {
    transform: rotate(180deg);
}

.footer-accordion__text {
    display: flex;
}

.footer-accordion__wrapper {
    flex: 1 1 auto;
    max-width: 100%;
    padding: 8px 24px 16px;
    font-size: 16px;
    line-height: 24px;
}

@media (forced-colors: active) {
    .footer-accordion__title:focus-visible {
        outline: 2px solid;
        outline-offset: -2px;
    }
}
</style>
