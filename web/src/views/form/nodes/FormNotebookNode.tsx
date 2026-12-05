import { useId, useState, type KeyboardEvent } from 'react'
import type { ArchElement } from '../../../api/types'
import { evaluateModifier } from '../../../expressions/evaluateExpression'
import { classNames } from '../../../ui/classNames'
import { childElements } from '../../common/archQueries'
import { useFormContext } from '../useFormContext'
import { FormNode } from './FormNode'

export function FormNotebookNode({ element }: { element: ArchElement }) {
  const { values } = useFormContext()
  const tabsId = useId()
  const [selectedPageIndex, setSelectedPageIndex] = useState(0)
  const pages = childElements(element).filter((page) => page.tag === 'page' && !evaluateModifier(page.attrs.invisible, values))
  if (pages.length === 0) {
    return null
  }
  // A page can disappear after an edit; fall back to the first visible one.
  const activeIndex = selectedPageIndex < pages.length ? selectedPageIndex : 0
  const activePage = pages[activeIndex]

  const moveSelection = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'ArrowRight' && event.key !== 'ArrowLeft') {
      return
    }
    const step = event.key === 'ArrowRight' ? 1 : -1
    const nextIndex = (activeIndex + step + pages.length) % pages.length
    setSelectedPageIndex(nextIndex)
    document.getElementById(`${tabsId}-tab-${nextIndex}`)?.focus()
  }

  return (
    <div className="flex flex-col">
      <div role="tablist" onKeyDown={moveSelection} className="flex gap-1 overflow-x-auto border-b border-border">
        {pages.map((page, index) => (
          <button
            key={index}
            id={`${tabsId}-tab-${index}`}
            type="button"
            role="tab"
            aria-selected={index === activeIndex}
            aria-controls={`${tabsId}-panel`}
            tabIndex={index === activeIndex ? 0 : -1}
            onClick={() => setSelectedPageIndex(index)}
            className={classNames(
              '-mb-px border-b-2 px-3 py-2 whitespace-nowrap',
              index === activeIndex ? 'border-accent font-medium text-accent' : 'border-transparent text-ink-muted hover:text-ink',
            )}
          >
            {page.attrs.string ?? page.attrs.name}
          </button>
        ))}
      </div>
      <div id={`${tabsId}-panel`} role="tabpanel" aria-labelledby={`${tabsId}-tab-${activeIndex}`} className="flex flex-col gap-4 pt-4">
        {activePage?.children.map((child, index) => (
          <FormNode key={`${activeIndex}-${index}`} node={child} />
        ))}
      </div>
    </div>
  )
}
