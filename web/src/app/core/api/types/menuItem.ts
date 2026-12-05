import type { Domain } from './domain';

export interface WindowAction {
  id: number;
  name: string;
  model: string;
  view_modes: string[];
  domain: Domain;
  context: Record<string, unknown>;
}

export interface MenuItem {
  id: number;
  name: string;
  sequence: number;
  icon?: string | null;
  color?: string | null;
  action: WindowAction | null;
  children: MenuItem[];
}
