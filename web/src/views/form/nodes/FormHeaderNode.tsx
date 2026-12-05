import type { ArchElement } from '../../../api/types'
import { evaluateModifier } from '../../../expressions/evaluateExpression'
import { childElements } from '../../common/archQueries'
import { useFormContext } from '../useFormContext'
import { FormNode } from './FormNode'

function isStatusbar(element: ArchElement): boolean {
  return element.tag === 'field' && element.attrs.widget === 'statusbar'
}

/** Buttons on the left, the statusbar field on the right. */
export function FormHeaderNode({ element }: { element: ArchElement }) {
  const { values } = useFormContext()
  const children = childElements(element).filter((child) => !evaluateModifier(child.attrs.invisible, values))
  if (children.length === 0) {
    return null
  }
  return (
    <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3 py-2">
      <div className="flex flex-wrap items-center gap-2">
        {children
          .filter((child) => !isStatusbar(child))
          .map((child, index) => (
            <FormNode key={index} node={child} />
          ))}
      </div>
      <div className="flex flex-wrap items-center gap-2">
        {children.filter(isStatusbar).map((child, index) => (
          <FormNode key={index} node={child} />
        ))}
      </div>
    </div>
  )
}
