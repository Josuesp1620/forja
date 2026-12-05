import { keepPreviousData, useQuery } from '@tanstack/react-query'
import { queryKeys } from '../api/queryKeys'
import { searchRead } from '../api/recordApi'
import type { SearchReadParameters } from '../api/types'

export function useSearchRead(model: string, parameters: SearchReadParameters, enabled: boolean) {
  return useQuery({
    queryKey: queryKeys.searchRead(model, parameters),
    queryFn: () => searchRead(model, parameters),
    enabled,
    staleTime: 30_000,
    placeholderData: keepPreviousData,
  })
}
