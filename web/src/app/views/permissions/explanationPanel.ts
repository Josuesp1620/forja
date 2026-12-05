import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { AccessExplanation, GrantVerdict } from '../../core/api/types/accessExplanation';
import { Badge, type BadgeTone } from '../../design/badge/badge';
import { Icon } from '../../design/icon/icon';
import type { IconName } from '../../design/icon/iconSet';

/** The answer of "why": the decision, its reason and every grant of the model with its verdict. */
@Component({
  selector: 'crisol-explanation-panel',
  imports: [Badge, Icon, TranslocoPipe],
  templateUrl: './explanationPanel.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ExplanationPanel {
  readonly explanation = input.required<AccessExplanation>();
  /** Names of roles and users by id, to name the grants' subjects. */
  readonly roleNames = input.required<ReadonlyMap<number, string>>();
  readonly userNames = input.required<ReadonlyMap<number, string>>();

  protected readonly decisionTone = computed<BadgeTone>(() => {
    switch (this.explanation().decision) {
      case 'allowed':
        return 'success';
      case 'approval':
        return 'warning';
      default:
        return 'danger';
    }
  });
  protected readonly decisionIcon = computed<IconName>(() => {
    switch (this.explanation().decision) {
      case 'allowed':
        return 'check';
      case 'approval':
        return 'hourglass';
      default:
        return 'ban';
    }
  });
  protected readonly decidingNames = computed(() =>
    this.explanation()
      .grants.filter((grant) => this.explanation().deciding_grant_ids.includes(grant.id))
      .map((grant) => grant.name)
      .join(', '),
  );
  /** Grants that apply to the user first, then the others. */
  protected readonly grants = computed(() =>
    [...this.explanation().grants].sort(
      (left, right) => Number(right.applies && right.covers) - Number(left.applies && left.covers),
    ),
  );

  protected subject(grant: GrantVerdict): string {
    if (grant.user_id !== null) {
      return this.userNames().get(grant.user_id) ?? `#${grant.user_id}`;
    }
    if (grant.group_id !== null) {
      return this.roleNames().get(grant.group_id) ?? `#${grant.group_id}`;
    }
    return '';
  }

  protected effectTone(grant: GrantVerdict): BadgeTone {
    return grant.effect === 'allow' ? 'success' : grant.effect === 'restrict' ? 'warning' : 'danger';
  }

  protected isDeciding(grant: GrantVerdict): boolean {
    return this.explanation().deciding_grant_ids.includes(grant.id);
  }

  protected verdictIcon(value: boolean | null): IconName {
    return value === null ? 'minus' : value ? 'check' : 'close';
  }
}
