export interface CategoryNode {
    key: string
    label: string
    children?: CategoryNode[]
}

export const categories = [
    { key: 'programming' },
    { key: 'design' },
    { key: 'video/audio' },
    { key: 'texts' },
    { key: 'marketing' },
    { key: 'seo' },
] as const

export const subcategories: CategoryNode[] = [
    {
        key: 'programming',
        label: 'Программирование',
        children: [
            {
                key: 'programming_sites',
                label: 'Сайты',
                children: [
                    {
                        key: 'programming_sites_new',
                        label: 'Новый сайт',
                    },
                    {
                        key: 'programming_sites_modification',
                        label: 'Доработка сайта',
                    },
                    {
                        key: 'programming_sites_copy',
                        label: 'Копия сайта',
                    },
                    {
                        key: 'programming_sites_security',
                        label: 'Безопасность сайта',
                    },
                ]
            },
            {
                key: 'programming_layout',
                label: 'Вёрстка',
                children: [
                    {
                        key: 'programming_layout_new',
                        label: 'Вёрстка по макету',
                    },
                    {
                        key: 'programming_layout_modification',
                        label: 'Доработка вёрстки',
                    },
                ]
            },
            {
                key: 'programming_desktop',
                label: 'Десктоп',
                children: [
                    {
                        key: 'programming_desktop_1c',
                        label: '1С',
                    },
                    {
                        key: 'programming_desktop_new',
                        label: 'Новая программа',
                    },
                ]
            },
            {
                key: 'programming_mobile',
                label: 'Мобильные приложения',
                children: [
                    {
                        key: 'programming_mobile_android',
                        label: 'Android',
                    },
                    {
                        key: 'programming_mobile_ios',
                        label: 'iOS',
                    },
                ]
            },
            {
                key: 'programming_scripts',
                label: 'Скрипты и боты',
                children: [
                    {
                        key: 'programming_scripts_new',
                        label: 'Скрипты',
                    },
                    {
                        key: 'programming_scripts_bots',
                        label: 'Чат-боты',
                    },
                    {
                        key: 'programming_scripts_parsers',
                        label: 'Парсеры',
                    },
                ]
            },
            {
                key: 'programming_games',
                label: 'Игры',
                children: [
                    {
                        key: 'programming_games_new',
                        label: 'Новая игра',
                    },
                    {
                        key: 'programming_games_server',
                        label: 'Игровой сервер',
                    },
                ]
            },
        ]
    },
    {
        key: 'design',
        label: 'Дизайн',
        children: [
            {
                key: 'design_web',
                label: 'Веб-дизайн',
                children: [
                    {
                        key: 'design_web_desktop',
                        label: 'Десктоп дизайн',
                    },
                    {
                        key: 'design_web_mobile',
                        label: 'Мобильный дизайн',
                    },
                    {
                        key: 'design_web_icons',
                        label: 'Дизайн иконок',
                    },
                    {
                        key: 'design_web_ux-ui',
                        label: 'UX/UI дизайн',
                    },
                ]
            },
            {
                key: 'design_branding',
                label: 'Логотип и брендинг',
                children: [
                    {
                        key: 'design_branding_logos',
                        label: 'Логотипы',
                    },
                    {
                        key: 'design_branding_corporate-identity',
                        label: 'Фирменный стиль',
                    },
                    {
                        key: 'design_branding_visiting-cards',
                        label: 'Визитки',
                    },
                ]
            },
        ]
    },
    {
        key: 'video/audio',
        label: 'Видео/аудио',
        children: []
    },
    {
        key: 'texts',
        label: 'Тексты',
        children: []
    },
    {
        key: 'marketing',
        label: 'Маркетинг',
        children: []
    },
    {
        key: 'seo',
        label: 'SEO',
        children: []
    },
]