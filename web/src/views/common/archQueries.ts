import type { ArchElement, ArchNode } from '../../api/types'

export function isArchElement(node: ArchNode): node is ArchElement {
  return 'tag' in node
}

export function childElements(element: ArchElement): ArchElement[] {
  return element.children.filter(isArchElement)
}

/** Every `<field>` of the arch in document order, without descending into a field's own sub-view. */
export function collectFieldElements(element: ArchElement): ArchElement[] {
  const fieldElements: ArchElement[] = []
  for (const child of childElements(element)) {
    if (child.tag === 'field') {
      fieldElements.push(child)
    } else {
      fieldElements.push(...collectFieldElements(child))
    }
  }
  return fieldElements
}

export function collectFieldNames(element: ArchElement): string[] {
  const names = collectFieldElements(element)
    .map((fieldElement) => fieldElement.attrs.name)
    .filter((name): name is string => Boolean(name))
  return [...new Set(names)]
}
