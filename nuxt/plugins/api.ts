export default defineNuxtPlugin((nuxtApp) => {
    const localePath = useLocalePath()

    const api = $fetch.create({
        baseURL: "http://localhost:8000",
        async onResponseError({ response }) {
            if (response.status === 401) {
                // await nuxtApp.runWithContext(() => navigateTo(localePath({name: 'signin'})));
            }
        },
        credentials: 'include',
        headers: useRequestHeaders(),
    });

    return {
        provide: {
            api,
        },
    };
});
