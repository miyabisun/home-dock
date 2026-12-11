import type { DockView, GroupView, ServiceView, Summary, Tone } from "./api";

export type TabId = "home" | "studio" | "dev" | "life" | "monitor";
export type ZoneFilter = "all" | "main" | "alt";
export type PinCols = 2 | 4;

export interface TabSpec {
  id: TabId;
  label: string;
  icon: string;
}

export const TABS: readonly TabSpec[] = [
  { id: "home", label: "ホーム", icon: "home" },
  { id: "studio", label: "制作", icon: "sparkles" },
  { id: "dev", label: "開発", icon: "terminal" },
  { id: "life", label: "暮らし", icon: "sliders" },
  { id: "monitor", label: "監視", icon: "activity" },
] as const;

export const ZONE_STORAGE_KEY = "home-dock:zone";
export const PINS_STORAGE_KEY = "home-dock:pins";
export const PIN_COLS_STORAGE_KEY = "home-dock:pin-cols";

function isTabId(value: string | undefined): value is TabId {
  return (
    value === "home" ||
    value === "studio" ||
    value === "dev" ||
    value === "life" ||
    value === "monitor"
  );
}

export function resolveGroupTab(group: GroupView): TabId {
  if (isTabId(group.tab)) return group.tab;
  if (group.kind === "studio") return "studio";
  if (group.kind === "monitor") return "monitor";
  return "life";
}

export function visibleTabs(dock: DockView): readonly TabSpec[] {
  const hasDev = dock.groups.some((group) => resolveGroupTab(group) === "dev");
  return hasDev ? TABS : TABS.filter((tab) => tab.id !== "dev");
}

export function resolveGroupTone(group: GroupView): Tone {
  if (group.tone) return group.tone;
  if (group.zone === "alt") return "rose";
  if (group.zone === "main" || group.kind === "studio") return "teal";
  return "default";
}

export function resolveServiceTone(
  service: ServiceView,
  group?: GroupView,
): Tone {
  if (service.tone && service.tone !== "default") return service.tone;
  if (group) {
    const groupTone = resolveGroupTone(group);
    if (groupTone !== "default") return groupTone;
  }
  return "slate";
}

export function availableZones(groups: GroupView[]): string[] {
  const zones: string[] = [];
  for (const group of groups) {
    if (group.zone && !zones.includes(group.zone)) {
      zones.push(group.zone);
    }
  }
  return zones;
}

export function matchesZone(group: GroupView, filter: ZoneFilter): boolean {
  if (filter === "all") return true;
  if (!group.zone) return true;
  return group.zone === filter;
}

export function hasStructuredLayout(
  dock: DockView,
  localPins: ReadonlySet<string>,
): boolean {
  for (const group of dock.groups) {
    if (group.kind === "studio" || group.kind === "monitor") return true;
    if (group.tab) return true;
    for (const svc of group.services) {
      if (svc.pinned || localPins.has(svc.id)) return true;
    }
  }
  return false;
}

export function studioGroups(
  dock: DockView,
  zoneFilter: ZoneFilter,
): GroupView[] {
  return dock.groups.filter(
    (group) => group.kind === "studio" && matchesZone(group, zoneFilter),
  );
}

export function homeGroups(dock: DockView): GroupView[] {
  return dock.groups.filter(
    (group) =>
      group.kind !== "studio" &&
      group.kind !== "monitor" &&
      resolveGroupTab(group) === "home" &&
      group.services.length > 0,
  );
}

export interface PinnedItem {
  service: ServiceView;
  group: GroupView;
}

export function pinnedServices(
  dock: DockView,
  localPins: ReadonlySet<string>,
): PinnedItem[] {
  const result: PinnedItem[] = [];
  for (const group of dock.groups) {
    if (group.kind === "studio" || resolveGroupTab(group) === "home") continue;
    for (const service of group.services) {
      if (service.pinned || localPins.has(service.id)) {
        result.push({ service, group });
      }
    }
  }
  return result;
}

export function groupsForTab(
  dock: DockView,
  tab: TabId,
  zoneFilter: ZoneFilter,
): GroupView[] {
  if (tab === "studio") {
    return dock.groups.filter(
      (g) =>
        ((g.kind === "studio" && resolveGroupTab(g) !== "dev") ||
          resolveGroupTab(g) === "studio") &&
        matchesZone(g, zoneFilter),
    );
  }
  if (tab === "dev") {
    return dock.groups.filter(
      (g) => resolveGroupTab(g) === "dev" && g.services.length > 0,
    );
  }
  if (tab === "life") {
    return dock.groups.filter(
      (g) =>
        g.kind !== "studio" &&
        g.kind !== "monitor" &&
        resolveGroupTab(g) !== "monitor" &&
        resolveGroupTab(g) !== "studio" &&
        resolveGroupTab(g) !== "dev",
    );
  }
  if (tab === "monitor") {
    const explicit = dock.groups.filter(
      (g) =>
        (g.kind === "monitor" && resolveGroupTab(g) !== "dev") ||
        resolveGroupTab(g) === "monitor",
    );
    if (explicit.length > 0) return explicit;
    return dock.groups
      .filter((g) => resolveGroupTab(g) !== "dev")
      .map((g) => ({
        ...g,
        services: g.services.filter((s) => s.status !== "unmonitored"),
      }))
      .filter((g) => g.services.length > 0);
  }
  return dock.groups;
}

export function searchDock(dock: DockView, query: string): GroupView[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return dock.groups;
  return dock.groups
    .map((group) => ({
      ...group,
      services: group.services.filter(
        (svc) =>
          svc.name.toLowerCase().includes(needle) ||
          svc.note.toLowerCase().includes(needle) ||
          svc.id.toLowerCase().includes(needle) ||
          group.title.toLowerCase().includes(needle) ||
          (svc.badge?.toLowerCase().includes(needle) ?? false) ||
          (group.badge?.toLowerCase().includes(needle) ?? false),
      ),
    }))
    .filter((group) => group.services.length > 0);
}

export function hasMonitorAlert(summary: Summary): boolean {
  return summary.down > 0 || summary.degraded > 0;
}

export function loadZoneFilter(): ZoneFilter {
  try {
    const stored = window.localStorage.getItem(ZONE_STORAGE_KEY);
    if (stored === "all" || stored === "main" || stored === "alt") {
      return stored;
    }
  } catch {
    // Ignore storage errors in restricted contexts.
  }
  return "all";
}

export function saveZoneFilter(filter: ZoneFilter): void {
  try {
    window.localStorage.setItem(ZONE_STORAGE_KEY, filter);
  } catch {
    // Ignore storage errors in restricted contexts.
  }
}

export function loadLocalPins(): Set<string> {
  try {
    const raw = window.localStorage.getItem(PINS_STORAGE_KEY);
    if (!raw) return new Set();
    const parsed: unknown = JSON.parse(raw);
    if (Array.isArray(parsed)) {
      return new Set(parsed.filter((v): v is string => typeof v === "string"));
    }
  } catch {
    // Ignore storage errors.
  }
  return new Set();
}

export function saveLocalPins(pins: ReadonlySet<string>): void {
  try {
    window.localStorage.setItem(PINS_STORAGE_KEY, JSON.stringify([...pins]));
  } catch {
    // Ignore storage errors.
  }
}

export function loadPinCols(): PinCols {
  try {
    const raw = window.localStorage.getItem(PIN_COLS_STORAGE_KEY);
    if (raw === "4") return 4;
  } catch {
    // Ignore storage errors.
  }
  return 2;
}

export function savePinCols(cols: PinCols): void {
  try {
    window.localStorage.setItem(PIN_COLS_STORAGE_KEY, String(cols));
  } catch {
    // Ignore storage errors.
  }
}
