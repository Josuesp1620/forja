import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../../design/icon/icon';
import { Select, type SelectOption } from '../../design/select/select';
import { Tooltip } from '../../design/tooltip/tooltip';
import type { CollectionState } from './collectionState';
import type { SearchArch } from './searchArch';

/** Filters, Group by and Favorites, opened from the search bar toggle. */
@Component({
  selector: 'crisol-search-menu',
  imports: [Icon, Select, Tooltip, TranslocoPipe],
  templateUrl: './searchMenu.html',
  host: {
    class:
      'absolute top-full right-0 left-0 z-30 mt-1 grid rounded-xl border border-line bg-surface px-1.5 py-3 ' +
      'shadow-overlay md:right-auto md:w-160 md:grid-cols-3',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchMenu {
  readonly state = input.required<CollectionState>();
  readonly arch = input.required<SearchArch>();
  readonly groupableFields = input.required<SelectOption[]>();

  protected readonly customGroupValue = computed(() => {
    const groupBy = this.state().groupBy()?.groupBy ?? '';
    return this.arch().groupBys.some((spec) => spec.groupBy === groupBy) ? '' : groupBy;
  });

  protected isFilterActive(filterName: string): boolean {
    return this.state().activeFilters().includes(filterName);
  }

  protected isGroupActive(groupBy: string): boolean {
    return this.state().groupBy()?.groupBy === groupBy;
  }

  protected chooseCustomGroup(fieldName: string): void {
    const option = this.groupableFields().find((candidate) => candidate.value === fieldName);
    if (option) {
      this.state().toggleGroupBy({ groupBy: option.value, label: option.label });
    } else {
      this.state().groupBy.set(null);
    }
  }

  protected itemClasses(active: boolean): string {
    return (
      'flex w-full items-center gap-1.5 rounded-sm px-2.5 py-1.75 text-left hover:bg-sunken disabled:cursor-not-allowed ' +
      'disabled:text-subtle disabled:hover:bg-transparent ' +
      (active ? 'font-semibold text-accent' : 'text-ink')
    );
  }
}
