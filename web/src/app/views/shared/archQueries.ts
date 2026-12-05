import type { ArchElement, ArchNode } from '../../core/api/types/viewArch';

export function isArchElement(node: ArchNode): node is ArchElement {
  return 'tag' in node;
}

export function childElements(element: ArchElement): ArchElement[] {
  return element.children.filter(isArchElement);
}

export function textContent(element: ArchElement): string {
  return element.children
    .map((child) => (isArchElement(child) ? textContent(child) : child.text))
    .join('')
    .trim();
}

/** Every `<field>` of a view, depth first, except those inside nested one2many sub-views. */
export function fieldElements(element: ArchElement): ArchElement[] {
  return childElements(element).flatMap((child) => (child.tag === 'field' ? [child] : fieldElements(child)));
}
