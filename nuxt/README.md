# NormWork Frontend

Nuxt 4 / Vue 3 / TypeScript клиент для фриланс-биржи NormWork.

## Запуск

```bash
npm install
npm run dev
```

Приложение доступно на `http://localhost:3000`.

## Переменные окружения

- `NUXT_PUBLIC_API_BASE` — адрес backend API (по умолчанию `http://localhost:8000`).
- `NUXT_PUBLIC_SITE_URL` — публичный адрес сайта для canonical, Open Graph и sitemap (по умолчанию `http://localhost:3000`).

## Сборка

```bash
npm run build
npm run preview
```

## SEO

- Мета-теги, Open Graph и canonical настроены через `usePageSeo` и i18n.
- JSON-LD разметка добавлена для главной, категорий и страниц объявлений.
- `robots.txt` и `sitemap.xml` генерируются серверными маршрутами Nitro.
