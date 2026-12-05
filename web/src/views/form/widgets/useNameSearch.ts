import { useQuery } from '@tanstack/react-query'
import { queryKeys } from '../../../api/queryKeys'
import { nameSearch } from '../../../api/recordApi'
import { useDebouncedValue } from '../../../hooks/useDebouncedValue'

const resultLimit = 8

export function useNameSearch(relation: string, text: string, enabled: boolean) {
  const debouncedText = useDebouncedValue(text, 250)
  return useQuery({
    queryKey: queryKeys.nameSearch(relation, debouncedText),
    queryFn: () => nameSearch(relation, debouncedText, resultLimit),
    enabled,
    staleTime: 30_000,
  })
}
