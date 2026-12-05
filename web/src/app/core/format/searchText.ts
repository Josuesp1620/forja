/** Case and accent insensitive matching, so "panaderia" finds "Panadería". */
export function normalizeSearchText(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase()
    .trim();
}

export function matchesSearch(text: string, query: string): boolean {
  const normalizedQuery = normalizeSearchText(query);
  return normalizedQuery === '' || normalizeSearchText(text).includes(normalizedQuery);
}
