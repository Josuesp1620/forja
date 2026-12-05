import type { SearchReadParameters, ViewType } from './types'

export const queryKeys = {
  session: ['session'] as const,
  menus: ['menus'] as const,
  fields: (model: string) => ['fields', model] as const,
  view: (model: string, viewType: ViewType) => ['view', model, viewType] as const,
  records: ['records'] as const,
  searchRead: (model: string, parameters: SearchReadParameters) => ['records', model, 'search_read', parameters] as const,
  read: (model: string, ids: number[], fields: string[]) => ['records', model, 'read', ids, fields] as const,
  nameSearch: (model: string, query: string) => ['records', model, 'name_search', query] as const,
}
