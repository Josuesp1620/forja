import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ApiError } from '../../api/ApiError'
import { describeError } from '../../api/describeError'
import { queryKeys } from '../../api/queryKeys'
import { createRecord, writeRecords } from '../../api/recordApi'
import type { ArchElement, FieldDescriptions, FieldValue, RecordValues, ServerRecord } from '../../api/types'
import { useToast } from '../../ui/toast/useToast'
import { collectMissingRequiredFields } from './collectMissingRequiredFields'
import { serializeChanges } from './serializeChanges'

/** Edited values over the stored record, and saving them (create or write of the changed values only). */
export function useFormEditor({
  model,
  recordId,
  record,
  fields,
  arch,
}: {
  model: string
  recordId: number | null
  record: ServerRecord | undefined
  fields: FieldDescriptions
  arch: ArchElement
}) {
  const { t } = useTranslation()
  const { showToast } = useToast()
  const queryClient = useQueryClient()
  const [changes, setChanges] = useState<RecordValues>({})
  const [validationRequested, setValidationRequested] = useState(false)
  const [serverError, setServerError] = useState<string | null>(null)

  const values: RecordValues = { ...record, ...changes }
  const missingFieldNames = collectMissingRequiredFields(arch, fields, values)
  const dirty = Object.keys(changes).length > 0

  const saveMutation = useMutation({
    mutationFn: async (): Promise<number> => {
      const serialized = serializeChanges(changes, fields)
      if (recordId === null) {
        return createRecord(model, serialized)
      }
      await writeRecords(model, [recordId], serialized)
      return recordId
    },
  })

  const setFieldValue = (fieldName: string, value: FieldValue) => {
    setChanges((current) => ({ ...current, [fieldName]: value }))
  }

  const discard = () => {
    setChanges({})
    setValidationRequested(false)
    setServerError(null)
  }

  const reportError = (error: unknown) => {
    if (error instanceof ApiError && error.isUnauthorized) {
      return
    }
    if (error instanceof ApiError && (error.status === 422 || error.status === 400)) {
      setServerError(describeError(error, t))
    } else {
      showToast('danger', describeError(error, t))
    }
  }

  /** Saves when needed and resolves to the record id, or null when nothing could be saved. */
  const persist = async (): Promise<number | null> => {
    if (missingFieldNames.length > 0) {
      setValidationRequested(true)
      return null
    }
    if (recordId !== null && !dirty) {
      return recordId
    }
    try {
      const savedId = await saveMutation.mutateAsync()
      await queryClient.invalidateQueries({ queryKey: queryKeys.records })
      setChanges({})
      setValidationRequested(false)
      setServerError(null)
      return savedId
    } catch (error) {
      reportError(error)
      return null
    }
  }

  return {
    values,
    dirty,
    saving: saveMutation.isPending,
    serverError,
    invalidFieldNames: new Set(validationRequested ? missingFieldNames : []),
    missingFieldLabels: validationRequested ? missingFieldNames.map((name) => fields[name]?.string ?? name) : [],
    setFieldValue,
    discard,
    persist,
    reportError,
  }
}
