import {
  LucideBlocks,
  LucideBoxes,
  LucideBriefcase,
  LucideCalendar,
  LucideChartColumn,
  LucideChartPie,
  LucideContact,
  LucideFactory,
  LucideFileText,
  LucideLayoutGrid,
  LucidePackage,
  LucideReceiptText,
  LucideSettings,
  LucideShoppingBag,
  LucideSlidersHorizontal,
  LucideTag,
  LucideTruck,
  LucideUsers,
  LucideWallet,
  type LucideIcon,
} from '@lucide/angular';

/**
 * Icons root menus may name (`icon` of GET /menus, a Lucide name). Unknown names fall back to `layout-grid`,
 * so a module can ship before its icon is added here.
 */
export const appIcons: Record<string, LucideIcon | undefined> = {
  blocks: LucideBlocks,
  boxes: LucideBoxes,
  briefcase: LucideBriefcase,
  calendar: LucideCalendar,
  'chart-column': LucideChartColumn,
  'chart-pie': LucideChartPie,
  contact: LucideContact,
  factory: LucideFactory,
  'file-text': LucideFileText,
  'layout-grid': LucideLayoutGrid,
  package: LucidePackage,
  'receipt-text': LucideReceiptText,
  settings: LucideSettings,
  'shopping-bag': LucideShoppingBag,
  'sliders-horizontal': LucideSlidersHorizontal,
  tag: LucideTag,
  truck: LucideTruck,
  users: LucideUsers,
  wallet: LucideWallet,
};

export const fallbackAppIcon = LucideLayoutGrid;
