import { useQuery } from '@tanstack/react-query'
import { fetchView } from '../api/modelApi'
import { queryKeys } from '../api/queryKeys'
import type { ViewType } from '../api/types'

export function useView(model: string, viewType: ViewType) {
  return useQuery({
    queryKey: queryKeys.view(model, viewType),
    queryFn: () => fetchView(model, viewType),
    staleTime: 10 * 60_000,
  })
}
