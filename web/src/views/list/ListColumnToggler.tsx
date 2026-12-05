import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '../../ui/Button'
import { Checkbox } from '../../ui/Checkbox'
import type { ListColumn } from './buildListColumns'

export function ListColumnToggler({
  optionalColumns,
  shownColumnNames,
  onToggle,
}: {
  optionalColumns: ListColumn[]
  shownColumnNames: Set<string>
  onToggle: (columnName: string) => void
}) {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  const containerRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open) {
      return
    }
    const closeOnOutsideClick = (event: MouseEvent) => {
      if (!containerRef.current?.contains(event.target as Node)) {
        setOpen(false)
      }
    }
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setOpen(false)
      }
    }
    document.addEventListener('mousedown', closeOnOutsideClick)
    document.addEventListener('keydown', closeOnEscape)
    return () => {
      document.removeEventListener('mousedown', closeOnOutsideClick)
      document.removeEventListener('keydown', closeOnEscape)
    }
  }, [open])

  return (
    <div ref={containerRef} className="relative">
      <Button variant="ghost" icon="columns" iconOnly aria-expanded={open} onClick={() => setOpen((current) => !current)}>
        {t('list.optionalColumns')}
      </Button>
      {open && (
        <div className="absolute top-full right-0 z-20 mt-1 w-56 rounded-md border border-border bg-surface-raised py-1 text-left font-normal shadow-raised">
          {optionalColumns.map((column) => (
            <label key={column.name} className="flex cursor-pointer items-center gap-2 px-3 py-1.5 text-ink hover:bg-surface-muted">
              <Checkbox checked={shownColumnNames.has(column.name)} onChange={() => onToggle(column.name)} />
              {column.label}
            </label>
          ))}
        </div>
      )}
    </div>
  )
}
