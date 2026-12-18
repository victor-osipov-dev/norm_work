export function getErrorMessage(error: unknown, fallback: string) {
    const message = (error as { data?: { message?: unknown } } | null)?.data?.message
    return typeof message === 'string' && message.trim() ? message : fallback
}

export function getErrorStatus(error: unknown) {
    const value = error as { statusCode?: number; status?: number } | null
    return value?.statusCode ?? value?.status ?? 0
}
