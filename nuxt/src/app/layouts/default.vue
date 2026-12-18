<template>
    <div class="flex flex-col gap-6 min-h-dvh">
        <AppHeader />

        <main class="contents">
            <slot />
        </main>

        <AppFooter />
    </div>
</template>
