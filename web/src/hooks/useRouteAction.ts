import { useParams } from 'react-router-dom'
import { findMenuTrail } from '../shell/menuTree'
import { useMenus } from './useMenus'

/** The window action named by the `:actionId` route parameter, read from the menus payload. */
export function useRouteAction() {
  const { actionId } = useParams()
  const menusQuery = useMenus()
  const trail = menusQuery.data ? findMenuTrail(menusQuery.data, Number(actionId)) : []
  const action = trail.at(-1)?.action ?? null
  return {
    action,
    rootMenuName: trail.length > 1 ? (trail[0]?.name ?? null) : null,
    isPending: menusQuery.isPending,
    error: menusQuery.error,
    refetch: menusQuery.refetch,
  }
}
