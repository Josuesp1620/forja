import { useQuery } from '@tanstack/react-query'
import { fetchFields } from '../api/modelApi'
import { queryKeys } from '../api/queryKeys'

export function useFields(model: string) {
  return useQuery({ queryKey: queryKeys.fields(model), queryFn: () => fetchFields(model), staleTime: 10 * 60_000 })
}
