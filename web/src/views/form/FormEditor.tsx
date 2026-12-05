import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useEffect, useEffectEvent, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useLocation, useNavigate } from 'react-router-dom'
import { ApiError } from '../../api/ApiError'
import { describeError } from '../../api/describeError'
import { queryKeys } from '../../api/queryKeys'
import { callMethod, unlinkRecords } from '../../api/recordApi'
import type { ArchElement, FieldDescriptions, WindowAction } from '../../api/types'
import { useReadRecords } from '../../hooks/useReadRecords'
import type { Breadcrumb } from '../../shell/Breadcrumbs'
import { Button } from '../../ui/Button'
import { ConfirmDialog } from '../../ui/ConfirmDialog'
import { InlineAlert } from '../../ui/InlineAlert'
import { StatusMessage } from '../../ui/StatusMessage'
import { useToast } from '../../ui/toast/useToast'
import { collectExpressionFieldNames } from '../../expressions/collectExpressionFieldNames'
import { collectFieldNames } from '../common/archQueries'
import { readRecordNavigationState, type RecordNavigationState } from '../common/RecordNavigationState'
import { FormContext } from './FormContext'
import { FormControlPanel } from './FormControlPanel'
import { FormSkeleton } from './FormSkeleton'
import { FormNode } from './nodes/FormNode'
import { UnsavedChangesDialog } from './UnsavedChangesDialog'
import { useFormEditor } from './useFormEditor'
import { useUnsavedChangesGuard } from './useUnsavedChangesGuard'

export function FormEditor({
  action,
  recordId,
  rootMenuName,
  fields,
  arch,
}: {
  action: WindowAction
  recordId: number | null
  rootMenuName: string | null
  fields: FieldDescriptions
  arch: ArchElement
}) {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const location = useLocation()
  const queryClient = useQueryClient()
  const { showToast } = useToast()
  const [deleteDialogOpen, setDeleteDialogOpen] = useState(false)

  const isNew = recordId === null
  const navigationState = readRecordNavigationState(location.state)
  const returnTo = navigationState?.returnTo ?? `/action/${action.id}`
  const fieldNames = [...new Set([...collectFieldNames(arch), ...collectExpressionFieldNames(arch)])].filter((name) => name in fields)
  const recordQuery = useReadRecords(action.model, isNew ? [] : [recordId], fieldNames, !isNew)
  const record = recordQuery.data?.[0]

  const editor = useFormEditor({ model: action.model, recordId, record, fields, arch })
  const guard = useUnsavedChangesGuard(editor.dirty)

  const buttonMutation = useMutation({
    mutationFn: ({ id, methodName }: { id: number; methodName: string }) => callMethod(action.model, methodName, [id]),
  })

  const deleteMutation = useMutation({
    mutationFn: (id: number) => unlinkRecords(action.model, [id]),
    onSuccess: async () => {
      showToast('success', t('form.deleted'))
      // Only mark stale: refetching now would read the deleted record; the list refetches on mount.
      await queryClient.invalidateQueries({ queryKey: queryKeys.records, refetchType: 'none' })
      guard.allowNextNavigation()
      void navigate(returnTo, { replace: true })
    },
    onError: (error) => {
      setDeleteDialogOpen(false)
      if (!(error instanceof ApiError && error.isUnauthorized)) {
        showToast('danger', describeError(error, t))
      }
    },
  })

  const busy = editor.saving || buttonMutation.isPending || deleteMutation.isPending

  const openRecord = (id: number, state: RecordNavigationState) => {
    guard.allowNextNavigation()
    void navigate(`/action/${action.id}/${id}`, { state, replace: true })
  }

  const save = async () => {
    if (busy || (!isNew && !editor.dirty)) {
      return
    }
    const savedId = await editor.persist()
    if (savedId === null) {
      return
    }
    showToast('success', t('form.saved'))
    if (isNew) {
      openRecord(savedId, { recordIds: [...(navigationState?.recordIds ?? []), savedId], returnTo })
    }
  }

  const discard = () => {
    if (isNew) {
      guard.allowNextNavigation()
      void navigate(returnTo)
      return
    }
    editor.discard()
  }

  const runObjectButton = async (methodName: string) => {
    const savedId = await editor.persist()
    if (savedId === null) {
      return
    }
    try {
      await buttonMutation.mutateAsync({ id: savedId, methodName })
      await queryClient.invalidateQueries({ queryKey: queryKeys.records })
    } catch (error) {
      editor.reportError(error)
    }
    if (isNew) {
      openRecord(savedId, { recordIds: [...(navigationState?.recordIds ?? []), savedId], returnTo })
    }
  }

  const recordIds = navigationState?.recordIds ?? []
  const position = recordId === null ? -1 : recordIds.indexOf(recordId)
  const moveRecord = async (step: number) => {
    const targetId = recordIds[position + step]
    if (targetId === undefined || !navigationState) {
      return
    }
    if (editor.dirty && (await editor.persist()) === null) {
      return
    }
    openRecord(targetId, navigationState)
  }

  const saveFromShortcut = useEffectEvent(() => {
    void save()
  })

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
        event.preventDefault()
        saveFromShortcut()
      }
    }
    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [])

  if (!isNew && recordQuery.isPending) {
    return <FormSkeleton />
  }
  if (!isNew && recordQuery.isError && !(recordQuery.error instanceof ApiError && recordQuery.error.status === 404)) {
    return (
      <div className="p-4">
        <StatusMessage
          tone="danger"
          title={t('errors.recordTitle')}
          description={describeError(recordQuery.error, t)}
          action={<Button onClick={() => void recordQuery.refetch()}>{t('common.retry')}</Button>}
        />
      </div>
    )
  }
  if (!isNew && !record) {
    return (
      <div className="p-4">
        <StatusMessage title={t('form.notFound')} description={t('form.notFoundHint')} />
      </div>
    )
  }

  const recordName = isNew ? t('form.newRecord') : typeof editor.values.name === 'string' && editor.values.name ? editor.values.name : `#${recordId}`
  const breadcrumbs: Breadcrumb[] = [
    ...(rootMenuName && rootMenuName !== action.name ? [{ label: rootMenuName }] : []),
    { label: action.name, to: returnTo },
    { label: recordName },
  ]

  return (
    <div className="flex flex-col gap-3 p-3 sm:p-4">
      <FormControlPanel
        breadcrumbs={breadcrumbs}
        isNew={isNew}
        dirty={editor.dirty}
        busy={busy}
        pager={position >= 0 ? { position, count: recordIds.length, onMove: (step) => void moveRecord(step) } : null}
        onSave={() => void save()}
        onDiscard={discard}
        onDelete={() => setDeleteDialogOpen(true)}
      />
      {editor.serverError && <InlineAlert message={editor.serverError} />}
      {editor.missingFieldLabels.length > 0 && (
        <InlineAlert message={t('form.missingRequired', { fields: editor.missingFieldLabels.join(', ') })} />
      )}
      <FormContext
        value={{
          model: action.model,
          fields,
          values: editor.values,
          invalidFieldNames: editor.invalidFieldNames,
          busy,
          setFieldValue: editor.setFieldValue,
          runObjectButton: (methodName) => void runObjectButton(methodName),
        }}
      >
        <div className="mx-auto w-full max-w-5xl">
          <FormNode node={arch} />
        </div>
      </FormContext>
      <ConfirmDialog
        open={deleteDialogOpen}
        title={t('form.deleteTitle')}
        message={t('form.deleteMessage', { name: recordName })}
        confirmLabel={t('form.delete')}
        busy={deleteMutation.isPending}
        onConfirm={() => {
          if (recordId !== null) {
            deleteMutation.mutate(recordId)
          }
        }}
        onClose={() => setDeleteDialogOpen(false)}
      />
      <UnsavedChangesDialog blocker={guard.blocker} />
    </div>
  )
}
