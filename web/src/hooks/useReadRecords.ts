import { keepPreviousData, useQuery } from '@tanstack/react-query'
import { queryKeys } from '../api/queryKeys'
import { readRecords } from '../api/recordApi'

export function useReadRecords(model: string, ids: number[], fields: string[], enabled = true) {
  return useQuery({
    queryKey: queryKeys.read(model, ids, fields),
    queryFn: () => readRecords(model, ids, fields),
    enabled: enabled && ids.length > 0,
    staleTime: 30_000,
    placeholderData: keepPreviousData,
  })
}
