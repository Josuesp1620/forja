import { useTranslation } from 'react-i18next'
import { useLocation, useNavigate } from 'react-router-dom'
import { describeError } from '../../api/describeError'
import type { WindowAction } from '../../api/types'
import { useFields } from '../../hooks/useFields'
import { useSearchRead } from '../../hooks/useSearchRead'
import { useView } from '../../hooks/useView'
import { Breadcrumbs } from '../../shell/Breadcrumbs'
import { Button } from '../../ui/Button'
import { StatusMessage } from '../../ui/StatusMessage'
import { KanbanSkeleton } from '../kanban/KanbanSkeleton'
import { KanbanView } from '../kanban/KanbanView'
import { buildListColumns } from '../list/buildListColumns'
import { ListSkeleton } from '../list/ListSkeleton'
import { ListView } from '../list/ListView'
import { collectFieldElements } from './archQueries'
import { buildSearchDomain } from './buildSearchDomain'
import { Pager } from './Pager'
import type { RecordNavigationState } from './RecordNavigationState'
import { SearchBox } from './SearchBox'
import { searchFieldNames } from './searchFieldNames'
import { pageSize, useCollectionUrlState } from './useCollectionUrlState'
import { ViewSwitcher } from './ViewSwitcher'

export type CollectionViewType = 'list' | 'kanban'

export function RecordCollectionView({
  action,
  viewTypes,
  rootMenuName,
}: {
  action: WindowAction
  viewTypes: CollectionViewType[]
  rootMenuName: string | null
}) {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const location = useLocation()
  const defaultViewType = viewTypes[0] ?? 'list'
  const urlState = useCollectionUrlState(defaultViewType)
  const viewType = viewTypes.find((candidate) => candidate === urlState.viewType) ?? defaultViewType

  const fieldsQuery = useFields(action.model)
  const archQuery = useView(action.model, viewType)
  const searchViewQuery = useView(action.model, 'search')

  const fields = fieldsQuery.data
  const arch = archQuery.data?.arch
  const cardFields =
    arch && fields
      ? collectFieldElements(arch).flatMap((element) => {
          const name = element.attrs.name
          const field = name ? fields[name] : undefined
          return name && field ? [{ name, field }] : []
        })
      : []
  const columns = arch && fields && viewType === 'list' ? buildListColumns(arch, fields) : []
  const requestedFieldNames = [...new Set((viewType === 'list' ? columns : cardFields).map((entry) => entry.name))]

  const searchReady = urlState.searchText === '' || !searchViewQuery.isPending
  const domain = buildSearchDomain(action.domain ?? [], searchFieldNames(searchViewQuery.data?.arch, fields), urlState.searchText)
  const recordsQuery = useSearchRead(
    action.model,
    {
      domain,
      fields: requestedFieldNames,
      order: urlState.order || undefined,
      limit: pageSize,
      offset: urlState.offset,
    },
    Boolean(arch && fields) && searchReady,
  )

  const records = recordsQuery.data?.records ?? []
  const returnTo = location.pathname + location.search

  const openRecord = (recordId: number) => {
    const state: RecordNavigationState = { recordIds: records.map((record) => record.id), returnTo }
    void navigate(`/action/${action.id}/${recordId}`, { state })
  }

  const createRecord = () => {
    const state: RecordNavigationState = { recordIds: [], returnTo }
    void navigate(`/action/${action.id}/new`, { state })
  }

  const setupError = fieldsQuery.error ?? archQuery.error
  const setupPending = fieldsQuery.isPending || archQuery.isPending

  const renderBody = () => {
    if (setupError) {
      return (
        <StatusMessage
          tone="danger"
          title={t('errors.viewTitle')}
          description={describeError(setupError, t)}
          action={
            <Button
              onClick={() => {
                void fieldsQuery.refetch()
                void archQuery.refetch()
              }}
            >
              {t('common.retry')}
            </Button>
          }
        />
      )
    }
    if (setupPending || recordsQuery.isPending) {
      return viewType === 'kanban' ? <KanbanSkeleton /> : <ListSkeleton columnCount={Math.max(columns.length, 3)} />
    }
    if (recordsQuery.isError) {
      return (
        <StatusMessage
          tone="danger"
          title={t('errors.recordsTitle')}
          description={describeError(recordsQuery.error, t)}
          action={<Button onClick={() => void recordsQuery.refetch()}>{t('common.retry')}</Button>}
        />
      )
    }
    if (records.length === 0) {
      return urlState.searchText ? (
        <StatusMessage title={t('collection.noResults', { text: urlState.searchText })} description={t('collection.noResultsHint')} />
      ) : (
        <StatusMessage
          title={t('collection.empty')}
          description={t('collection.emptyHint')}
          action={
            <Button variant="primary" icon="plus" onClick={createRecord}>
              {t('common.new')}
            </Button>
          }
        />
      )
    }
    if (viewType === 'kanban') {
      return <KanbanView cardFields={cardFields} records={records} stale={recordsQuery.isPlaceholderData} onOpenRecord={openRecord} />
    }
    return (
      <ListView
        key={action.id}
        columns={columns}
        records={records}
        order={urlState.order}
        stale={recordsQuery.isPlaceholderData}
        onSort={urlState.setOrder}
        onOpenRecord={openRecord}
      />
    )
  }

  return (
    <div className="flex flex-col gap-3 p-3 sm:p-4">
      <Breadcrumbs items={[...(rootMenuName && rootMenuName !== action.name ? [{ label: rootMenuName }] : []), { label: action.name }]} />
      <div className="flex flex-wrap items-center gap-2">
        <Button variant="primary" icon="plus" onClick={createRecord}>
          {t('common.new')}
        </Button>
        <div className="order-last w-full sm:order-none sm:w-auto sm:flex-1">
          <SearchBox key={action.id} initialText={urlState.searchText} onSearch={urlState.setSearchText} />
        </div>
        <span className="flex-1 sm:hidden" />
        <Pager offset={urlState.offset} limit={pageSize} total={recordsQuery.data?.total ?? 0} onChange={urlState.setOffset} />
        <ViewSwitcher viewTypes={viewTypes} activeViewType={viewType} onChange={urlState.setViewType} />
      </div>
      {renderBody()}
    </div>
  )
}
