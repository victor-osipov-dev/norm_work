import type { Categories, PostsByCategory } from "~/src/shared/types"
import type { IPost } from "./post_types" 

export const usePostStore = defineStore('post', () => {
    const { $api } = useNuxtApp()
    const posts_by_category = useNuxtData('posts_by_category')
    const posts = ref<IPost[]>([])
    const all_posts = computed<IPost[]>(() => {
        return posts.value.concat(
            ...Object.values(posts_by_category.data.value ?? {})
        )
    })


    function fetchPost(id: number): Promise<IPost> {
        return $api('/posts/' + id)
    }

    function addPost(post: IPost) {
        posts.value.push(post)
    }



    return {
        posts,
        all_posts,
        posts_by_category,
        fetchPost,
        addPost
    }
})