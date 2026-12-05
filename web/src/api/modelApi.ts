import { apiRequest } from './apiRequest'
import type { FieldDescriptions, ViewDescription, ViewType } from './types'

export function fetchFields(model: string): Promise<FieldDescriptions> {
  return apiRequest<FieldDescriptions>(`/models/${encodeURIComponent(model)}/fields`)
}

export function fetchView(model: string, viewType: ViewType): Promise<ViewDescription> {
  return apiRequest<ViewDescription>(`/models/${encodeURIComponent(model)}/views/${viewType}`)
}
