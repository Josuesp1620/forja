import { apiRequest } from './apiRequest'
import type { MenuItem } from './types'

export function fetchMenus(): Promise<MenuItem[]> {
  return apiRequest<MenuItem[]>('/menus')
}
