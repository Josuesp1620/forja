import { apiPost } from './apiRequest'
import type { NameSearchResult, RecordValues, SearchReadParameters, SearchReadResult, ServerRecord } from './types'

function modelPath(model: string, endpoint: string): string {
  return `/models/${encodeURIComponent(model)}/${endpoint}`
}

export function searchRead(model: string, parameters: SearchReadParameters): Promise<SearchReadResult> {
  return apiPost<SearchReadResult>(modelPath(model, 'search_read'), parameters)
}

export async function readRecords(model: string, ids: number[], fields: string[]): Promise<ServerRecord[]> {
  const result = await apiPost<{ records: ServerRecord[] }>(modelPath(model, 'read'), { ids, fields })
  return result.records
}

export async function createRecord(model: string, values: RecordValues): Promise<number> {
  const result = await apiPost<{ id: number }>(modelPath(model, 'create'), { values })
  return result.id
}

export async function writeRecords(model: string, ids: number[], values: RecordValues): Promise<void> {
  await apiPost<{ ok: boolean }>(modelPath(model, 'write'), { ids, values })
}

export async function unlinkRecords(model: string, ids: number[]): Promise<void> {
  await apiPost<{ ok: boolean }>(modelPath(model, 'unlink'), { ids })
}

export async function nameSearch(model: string, query: string, limit: number): Promise<NameSearchResult[]> {
  const result = await apiPost<{ results: NameSearchResult[] }>(modelPath(model, 'name_search'), { query, limit })
  return result.results
}

export async function callMethod(model: string, method: string, ids: number[]): Promise<unknown> {
  const result = await apiPost<{ result: unknown }>(modelPath(model, `call/${encodeURIComponent(method)}`), {
    ids,
    arguments: {},
  })
  return result.result
}
