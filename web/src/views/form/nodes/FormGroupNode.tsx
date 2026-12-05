import type { ArchElement } from '../../../api/types'
import { evaluateModifier } from '../../../expressions/evaluateExpression'
import { childElements } from '../../common/archQueries'
import { useFormContext } from '../useFormContext'
import { FormFieldRow } from './FormFieldRow'
import { FormNode } from './FormNode'

/** A group of groups lays them out as columns; a group of fields is a label/value grid. */
export function FormGroupNode({ element }: { element: ArchElement }) {
  const { values } = useFormContext()
  const children = childElements(element)
  const title = element.attrs.string
  const columns = children.length > 0 && children.every((child) => child.tag === 'group')

  return (
    <section className="flex min-w-0 flex-col gap-2">
      {title && <h3 className="border-b border-border pb-1 text-sm font-semibold tracking-wide text-ink-muted uppercase">{title}</h3>}
      {columns ? (
        <div className="grid gap-x-10 gap-y-4 lg:grid-cols-2">
          {children.map((child, index) => (
            <FormNode key={index} node={child} />
          ))}
        </div>
      ) : (
        <div className="grid grid-cols-1 items-start gap-x-4 gap-y-1 sm:grid-cols-[minmax(7rem,11rem)_minmax(0,1fr)] sm:gap-y-2">
          {children.map((child, index) => {
            if (child.tag === 'field') {
              return <FormFieldRow key={index} element={child} />
            }
            if (evaluateModifier(child.attrs.invisible, values)) {
              return null
            }
            return (
              <div key={index} className="sm:col-span-2">
                <FormNode node={child} />
              </div>
            )
          })}
        </div>
      )}
    </section>
  )
}
