const numberFormatter = new Intl.NumberFormat('ru-RU')

export function format(value: number) {
    return numberFormatter.format(value)
}
