import { useSearchParams } from 'react-router-dom'

export const pageSize = 80

/** Search text, page, sort order and view type of a list or kanban, kept in the URL so Back restores them. */
export function useCollectionUrlState(defaultViewType: string) {
  const [searchParams, setSearchParams] = useSearchParams()

  const searchText = searchParams.get('q') ?? ''
  const offset = Math.max(0, Number(searchParams.get('offset')) || 0)
  const order = searchParams.get('order') ?? ''
  const viewType = searchParams.get('view') ?? defaultViewType

  const update = (changes: Record<string, string | number | null>, replace = false) => {
    setSearchParams(
      (current) => {
        const next = new URLSearchParams(current)
        for (const [key, value] of Object.entries(changes)) {
          if (value === null || value === '' || value === 0) {
            next.delete(key)
          } else {
            next.set(key, String(value))
          }
        }
        return next
      },
      { replace },
    )
  }

  return {
    searchText,
    offset,
    order,
    viewType,
    setSearchText: (text: string) => update({ q: text, offset: null }, true),
    setOffset: (nextOffset: number) => update({ offset: nextOffset }),
    setOrder: (nextOrder: string) => update({ order: nextOrder, offset: null }),
    setViewType: (nextViewType: string) => update({ view: nextViewType === defaultViewType ? null : nextViewType }),
  }
}
