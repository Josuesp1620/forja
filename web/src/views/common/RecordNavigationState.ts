/** Router state carried from a list or kanban into the form, for the record pager and the way back. */
export interface RecordNavigationState {
  recordIds: number[]
  returnTo: string
}

export function readRecordNavigationState(state: unknown): RecordNavigationState | null {
  if (typeof state !== 'object' || state === null || !('recordIds' in state) || !('returnTo' in state)) {
    return null
  }
  return state as RecordNavigationState
}
