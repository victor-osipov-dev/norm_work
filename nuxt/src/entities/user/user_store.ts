import type { IUser } from "./user_types"

export const useUserStore = defineStore('user', () => {
    const localePath = useLocalePath()
    const is_login = computed(() => user.data ? true : false)
    const user = useNuxtData<null>('user_data')
    const { $api } = useNuxtApp()
    
    
    function logout() {
        console.log(user.data);
        navigateTo(localePath({name: 'signin'}))
        clearNuxtData('user_data')
        $api('/user/logout')
    }

    return {
        is_login,
        user,
        logout
    }
})