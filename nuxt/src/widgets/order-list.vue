<template>
    <div class="container mx-auto">
        <div class="order-list grid gap-4 mb-6">
            <AppOrder
                v-for="order in orders"
                :order
                @toggle:is_favorite="toggleFavorite(order)"></AppOrder>
        </div>

        <v-pagination :length="4"></v-pagination>
    </div>
</template>

<script setup lang="ts">
import type { IOrder } from "../entities/order/order_types";

const orders = ref<IOrder[]>([
    {
        id: 1,
        title: "Доработка фронтенда на Vue JS",
        description: `Нужно доработать фронтенд на Vue JS 3 для mini-app в Telegram. Ничего из API Telegram использовать не понадобится, чисто vue js, просто сообщаю для контекста.
ТЗ доступно по ссылке на гугл док: https://docs.google.com/document/d/18T6-nCj5kAbG28L2iu3k8uZv2xAjzDWBSfOf0Ni6_Ug/edit?usp=sharing
В ТЗ написал задачи с пояснениями и примерами + вводными в начале.
Работа будет через github -- я дам доступ.
По срокам -- хочется успеть за 3-5 дней.`,
        user: {
            id: 1,
            email: 'test@gmail.com',
            first_name: "Victor",
            last_name: "Osipov",
            feedbacks_number: 5,
            rating: 5,
            balance: 0,
        },
        number_feedbacks: 2,
        min_price: 2000,
        max_price: 9000,
        is_favorite: true,
        is_viewed: false,
    },
    {
        id: 2,
        title: "Верстка на Vue",
        description: `Нужна верстка на Vue для одного из проектов (интернет-магазин) с интеграцией с Api. Техническое задание предоставлю индивидуально. Просьба показать и описать ваши работы на Vue, и уточнить вашу ставку часа. Приоритет отдаю внимательному и аккуратному исполнителю.`,
        user: {
            id: 2,
            email: 'test@gmail.com',
            first_name: "Victor",
            last_name: "Osipov",
            feedbacks_number: 15,
            rating: 5,
            balance: 0,
        },
        number_feedbacks: 10,
        min_price: 30000,
        max_price: 180000,
        is_favorite: false,
        is_viewed: false,
    },
    {
        id: 3,
        title: "Fullstack разработка Telegram Mini Apps",
        description: `Мы - агентство blesstor.agency, агентство разработки чат-ботов и mini apps под ключ. Ищем в свою команду fullstack девелопера для разработки telegram mini apps на долгосрочное сотрудничество
Стек:
- JavaScript, node js, vue js, html, css
- Базы данных: PostgreSQL/Mysql, redis
В отклике отправлять:
1) Примеры выполненых вами мини приложений (Если нету то сайтов)
2) Рассказ о себе, ваш стэк, опыт работы и тд.`,
        user: {
            id: 3,
            email: 'test@gmail.com',
            first_name: "Victor",
            last_name: "Osipov",
            feedbacks_number: 5,
            rating: 5,
            balance: 0,
        },
        number_feedbacks: 7,
        min_price: 60000,
        max_price: 200000,
        is_favorite: false,
        is_viewed: false,
    },
]);

function toggleFavorite(order: IOrder) {
    order.is_favorite = !order.is_favorite;
}
</script>

<style scoped>
.order-list {
    @screen xl {
        grid-template-columns: max-content 800px auto;
    }
}
</style>
