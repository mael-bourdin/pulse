export function parseNumber(text: string): number | undefined {
  const normalized = text.replace(/\s/g, '').replace(',', '.')
  return /^-?\d+(\.\d+)?$/.test(normalized) ? Number(normalized) : undefined
}

export function formatNumber(value: number): string {
  return value.toLocaleString('fr-FR')
}
