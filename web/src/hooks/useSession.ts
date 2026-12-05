import { useQuery } from '@tanstack/react-query'
import { queryKeys } from '../api/queryKeys'
import { fetchSession } from '../api/sessionApi'

export function useSession() {
  return useQuery({ queryKey: queryKeys.session, queryFn: fetchSession, staleTime: 5 * 60_000 })
}
