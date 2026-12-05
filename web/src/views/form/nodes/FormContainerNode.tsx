import type { ArchElement } from '../../../api/types'
import { FormNode } from './FormNode'

/** `form`, `div` and any tag without its own renderer: a plain vertical container. */
export function FormContainerNode({ element }: { element: ArchElement }) {
  return (
    <div className={element.tag === 'form' ? 'flex flex-col gap-4' : 'flex flex-col gap-2'}>
      {element.children.map((child, index) => (
        <FormNode key={index} node={child} />
      ))}
    </div>
  )
}
