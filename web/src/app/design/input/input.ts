import { Directive, computed, input } from '@angular/core';

export type InputAppearance = 'boxed' | 'inline' | 'title';

/**
 * Text control look. `boxed` is the toolbar/dialog input; `inline` is the form field: always boxed, plain text
 * when read-only.
 */
@Directive({
  selector: 'input[crisolInput], textarea[crisolInput]',
  host: {
    '[class]': 'classes()',
    '[attr.aria-invalid]': 'invalid() || null',
  },
})
export class Input {
  private static readonly appearanceClasses: Record<InputAppearance, string> = {
    boxed: 'h-8 rounded-md border-line-strong px-2.5 placeholder:text-subtle',
    inline: 'h-8 rounded-md border-line px-2.5 placeholder:text-subtle hover:border-line-strong',
    title:
      'rounded-sm border-transparent px-2 py-0.5 placeholder:text-subtle text-4xl font-semibold tracking-tight hover:border-line-strong',
  };

  readonly appearance = input<InputAppearance>('boxed');
  readonly invalid = input(false);
  readonly dirty = input(false);

  protected readonly classes = computed(() =>
    [
      'w-full min-w-0 border text-ink outline-none transition-[border-color,box-shadow]',
      'focus:border-accent focus:ring-3 focus:ring-accent-soft disabled:cursor-not-allowed disabled:text-muted',
      'read-only:border-transparent read-only:bg-transparent read-only:focus:ring-0',
      Input.appearanceClasses[this.appearance()],
      this.appearance() === 'title' ? '' : 'text-base',
      this.dirty() ? 'bg-dirty' : this.appearance() === 'title' ? 'bg-transparent' : 'bg-surface',
      this.invalid() ? 'border-danger hover:border-danger' : '',
    ].join(' '),
  );
}
