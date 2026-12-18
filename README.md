# NormWork

Маркетплейс фриланс-услуг: каталог постов по категориям, поиск, заказы, отзывы и рейтинги, профиль, авторизация (email/пароль + OAuth Google/Yandex).

## Стек

- **Backend:** [Laravel Rust](https://laravel.com/rust) 0.4 (Axum/Tokio), SQLite, сессии в БД, CSRF-защита, встроенный social login (Google) + кастомный драйвер Yandex.
- **Frontend:** Nuxt 4.7 / Vue 3.5 / TypeScript, Tailwind CSS, `@nuxtjs/i18n`, собственные UI-компоненты без тяжёлых библиотек.

Docker в проекте не используется.

## Требования

- Rust 1.99+
- Node.js 22.21+ (Nuxt 4.7 требует `^22.22.3 || ^24.15.0 || >=26.0.0`)
- Git

## Запуск

### 1. Backend

```bash
cd backend
cp .env.example .env

cargo run -- key:generate
cargo run -- migrate --seed
cargo run
```

- Сервер поднимется на `http://127.0.0.1:8000`.
- SQLite-база `backend/storage/app/database.sqlite` создаётся автоматически.
- Сидер заполняет базу стартовыми постами, заказами и тестовым пользователем:
  - email: `test@example.com`
  - пароль: `password123`
- OAuth: укажите `GOOGLE_CLIENT_ID/SECRET` и `YANDEX_CLIENT_ID/SECRET` в `backend/.env`.
  Redirect URI:
  - `http://localhost:8000/auth/google/callback`
  - `http://localhost:8000/auth/yandex/callback`

### 2. Frontend

```bash
cd nuxt
npm install
npm run dev
```

- Фронтенд: `http://localhost:3000`.
- Адрес API задаётся через `NUXT_PUBLIC_API_BASE` (по умолчанию `http://localhost:8000`).
- Публичный адрес сайта для canonical/Open Graph/sitemap задаётся через `NUXT_PUBLIC_SITE_URL` (по умолчанию `http://localhost:3000`).
- Сессия хранится в HttpOnly cookie, для изменяющих запросов фронтенд автоматически отправляет `X-XSRF-TOKEN` из cookie `XSRF-TOKEN` (CSRF-защита Laravel Rust).
- SEO: мета-теги, Open Graph, canonical, JSON-LD, `robots.txt` и `sitemap.xml` (`/sitemap.xml`).

## Основные эндпоинты API

| Метод | Путь | Описание |
| --- | --- | --- |
| POST | `/user/register` | Регистрация |
| POST | `/auth/signin` | Вход |
| POST | `/auth/logout`, GET `/user/logout` | Выход |
| GET | `/auth/{google\|yandex}/redirect` | OAuth редирект |
| GET | `/auth/{google\|yandex}/callback` | OAuth callback |
| GET | `/user/profile` | Профиль (auth) |
| GET | `/posts/by_category` | Посты по категориям |
| GET | `/posts/search?query=&min_price=&max_price=&category=&page=&per_page=` | Поиск постов |
| GET | `/posts/{id}` | Пост |
| POST | `/posts` | Создать пост (auth) |
| PUT / DELETE | `/posts/{id}` | Изменить/удалить свой пост (auth) |
| POST | `/posts/{id}/favorite` | Добавить/убрать из избранного (auth) |
| GET | `/feedbacks/{post}` | Отзывы поста |
| POST | `/posts/feedback/{post}` | Добавить отзыв (auth) |
| GET | `/orders?query=&min_price=&max_price=&category=&page=&per_page=` | Заказы с фильтрацией и пагинацией |
| POST | `/orders/{id}/favorite` | Избранный заказ (auth) |
| POST | `/messages` | Сообщение в поддержку или связь по заказу/объявлению |

Параметр `category` в `/posts/search` и `/orders` поддерживает несколько категорий через запятую: например, `category=programming,design`.

## Безопасность

- Секреты не хранятся в репозитории: используется `backend/.env` (шаблон — `backend/.env.example`).
- CORS ограничен origins `http://localhost:3000` и `http://127.0.0.1:3000` с `credentials: true`.
- Пароли хешируются bcrypt (Laravel Rust `PasswordHash`).
- Валидация запросов описана декларативно через `#[laravel::input]` / `#[validate(...)]`.
- Изменение и удаление постов доступно только владельцу.
