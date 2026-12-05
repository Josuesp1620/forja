import { ChangeDetectionStrategy, Component } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';

@Component({
  selector: 'crisol-not-found-page',
  imports: [Button, EmptyState, RouterLink, TranslocoPipe],
  template: `
    <crisol-empty-state icon="error" [title]="'notFound.title' | transloco" [description]="'notFound.hint' | transloco">
      <a crisol-button variant="primary" routerLink="/crisol">{{ 'notFound.home' | transloco }}</a>
    </crisol-empty-state>
  `,
  host: { class: 'grid min-h-dvh place-items-center' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NotFoundPage {}
