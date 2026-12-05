import type { ArchElement } from '../../../api/types'
import { FormNode } from './FormNode'

export function FormSheetNode({ element }: { element: ArchElement }) {
  return (
    <div className="flex flex-col gap-5 rounded-lg border border-border bg-surface p-4 sm:p-6">
      {element.children.map((child, index) => (
        <FormNode key={index} node={child} />
      ))}
    </div>
  )
}
