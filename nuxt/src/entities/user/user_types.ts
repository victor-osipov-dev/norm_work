export interface IUser {
    id: number,
    first_name: string,
    email?: string,
    last_name: string,
    avatar?: string,
    rating?: number,
    feedbacks_number: number,
    balance: number
}