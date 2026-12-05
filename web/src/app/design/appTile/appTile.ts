import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { LucideDynamicIcon } from '@lucide/angular';
import { appIcons, fallbackAppIcon } from './appIconSet';

export type AppTileSize = 'lg' | 'md' | 'sm' | 'xs';

/** App icon: a Lucide glyph in white on the app color, as root menus describe it. */
@Component({
  selector: 'crisol-app-tile',
  imports: [LucideDynamicIcon],
  template: `<svg
    [lucideIcon]="glyph()"
    [strokeWidth]="1.75"
    class="size-[46%] text-on-accent"
    aria-hidden="true"
  ></svg>`,
  host: {
    '[class]': 'classes()',
    '[style.--tile]': 'tileColor()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppTile {
  private static readonly sizeClasses: Record<AppTileSize, string> = {
    lg: 'size-17 rounded-4xl app-tile',
    md: 'size-15 rounded-tile app-tile',
    sm: 'size-6.5 rounded-md app-tile-flat',
    xs: 'size-6 rounded-sm app-tile-flat',
  };

  readonly icon = input<string | null | undefined>(null);
  readonly color = input<string | null | undefined>(null);
  readonly size = input<AppTileSize>('lg');

  protected readonly glyph = computed(() => appIcons[this.icon() ?? ''] ?? fallbackAppIcon);
  protected readonly tileColor = computed(() => this.color() ?? 'var(--color-accent)');
  protected readonly classes = computed(() => `grid shrink-0 place-items-center ${AppTile.sizeClasses[this.size()]}`);
}
