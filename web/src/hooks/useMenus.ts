import { useQuery } from '@tanstack/react-query'
import { fetchMenus } from '../api/menuApi'
import { queryKeys } from '../api/queryKeys'

export function useMenus() {
  return useQuery({ queryKey: queryKeys.menus, queryFn: fetchMenus, staleTime: 10 * 60_000 })
}
