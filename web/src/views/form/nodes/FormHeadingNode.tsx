import type { ArchElement } from '../../../api/types'
import { FormNode } from './FormNode'

const headingClassNames: Record<string, string> = {
  h1: 'text-2xl font-semibold',
  h2: 'text-xl font-semibold',
  h3: 'text-lg font-semibold',
}

/** Odoo titles a form with `<h1><field name="name"/></h1>`; the input inherits the heading size. */
export function FormHeadingNode({ element }: { element: ArchElement }) {
  const Heading = element.tag as 'h1' | 'h2' | 'h3'
  return (
    <Heading className={`text-ink ${headingClassNames[element.tag] ?? ''}`}>
      {element.children.map((child, index) => (
        <FormNode key={index} node={child} />
      ))}
    </Heading>
  )
}
