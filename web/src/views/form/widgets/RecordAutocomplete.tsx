import { useId, useState, type KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'
import type { Many2oneValue } from '../../../api/types'
import { classNames } from '../../../ui/classNames'
import { Icon } from '../../../ui/Icon'
import { inputClassName } from '../../../ui/inputClassName'
import { Skeleton } from '../../../ui/Skeleton'
import { useNameSearch } from './useNameSearch'

/** Combobox over name_search of a related model, shared by many2one and many2many inputs. */
export function RecordAutocomplete({
  inputId,
  relation,
  displayText,
  excludedIds = [],
  required = false,
  invalid = false,
  placeholder,
  onSelect,
  onClear,
}: {
  inputId: string
  relation: string
  displayText: string
  excludedIds?: number[]
  required?: boolean
  invalid?: boolean
  placeholder?: string
  onSelect: (record: Many2oneValue) => void
  onClear?: () => void
}) {
  const { t } = useTranslation()
  const listboxId = useId()
  const [open, setOpen] = useState(false)
  const [typedText, setTypedText] = useState<string | null>(null)
  const [activeIndex, setActiveIndex] = useState(0)
  const searchQuery = useNameSearch(relation, typedText ?? '', open)
  const results = (searchQuery.data ?? []).filter(([id]) => !excludedIds.includes(id))

  const close = () => {
    setOpen(false)
    setTypedText(null)
    setActiveIndex(0)
  }

  const choose = (record: Many2oneValue) => {
    onSelect(record)
    close()
  }

  const handleKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      setOpen(true)
      setActiveIndex((index) => Math.min(index + 1, Math.max(results.length - 1, 0)))
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      setActiveIndex((index) => Math.max(index - 1, 0))
    } else if (event.key === 'Enter' && open) {
      event.preventDefault()
      const activeResult = results[activeIndex]
      if (activeResult) {
        choose(activeResult)
      }
    } else if (event.key === 'Escape' && open) {
      event.stopPropagation()
      close()
    }
  }

  const activeOptionId = open && results[activeIndex] ? `${listboxId}-${activeIndex}` : undefined

  return (
    <div className="relative">
      <input
        id={inputId}
        role="combobox"
        aria-expanded={open}
        aria-controls={listboxId}
        aria-autocomplete="list"
        aria-activedescendant={activeOptionId}
        aria-required={required}
        aria-invalid={invalid || undefined}
        autoComplete="off"
        value={typedText ?? displayText}
        placeholder={placeholder ?? t('autocomplete.placeholder')}
        onFocus={(event) => {
          event.target.select()
          setOpen(true)
        }}
        onBlur={close}
        onChange={(event) => {
          setTypedText(event.target.value)
          setActiveIndex(0)
          setOpen(true)
        }}
        onKeyDown={handleKeyDown}
        className={inputClassName(invalid, onClear && displayText ? 'pr-8' : undefined)}
      />
      {onClear && displayText && (
        <button
          type="button"
          onMouseDown={(event) => event.preventDefault()}
          onClick={onClear}
          aria-label={t('autocomplete.clear')}
          className="absolute top-1/2 right-1.5 -translate-y-1/2 rounded-sm p-0.5 text-ink-subtle hover:text-ink"
        >
          <Icon name="close" className="size-3.5" />
        </button>
      )}
      {open && (
        <ul
          id={listboxId}
          role="listbox"
          className="absolute top-full right-0 left-0 z-30 mt-1 max-h-64 overflow-y-auto rounded-md border border-border bg-surface-raised py-1 shadow-raised"
        >
          {searchQuery.isPending && (
            <li className="flex flex-col gap-2 px-3 py-2" aria-busy="true">
              <Skeleton className="h-4 w-3/4" />
              <Skeleton className="h-4 w-1/2" />
            </li>
          )}
          {searchQuery.isError && <li className="px-3 py-2 text-danger">{t('autocomplete.error')}</li>}
          {searchQuery.isSuccess && results.length === 0 && <li className="px-3 py-2 text-ink-muted">{t('autocomplete.noResults')}</li>}
          {results.map((result, index) => (
            <li
              key={result[0]}
              id={`${listboxId}-${index}`}
              role="option"
              aria-selected={index === activeIndex}
              onMouseDown={(event) => event.preventDefault()}
              onMouseEnter={() => setActiveIndex(index)}
              onClick={() => choose(result)}
              className={classNames('cursor-pointer truncate px-3 py-1.5 text-ink', index === activeIndex && 'bg-accent-soft')}
            >
              {result[1]}
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
