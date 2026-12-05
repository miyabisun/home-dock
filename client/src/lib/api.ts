import type { ServiceLink } from "./links";

export type HealthStatus =
  "ok" | "degraded" | "down" | "unmonitored" | "pending";

export type GroupKind = "apps" | "studio" | "monitor";

export type Tone = "default" | "teal" | "rose" | "amber" | "blue" | "slate";

export interface ExtractedField {
  label: string;
  value: string;
}

export interface ActionView {
  id: string;
  label: string;
}

export interface ServiceView {
  id: string;
  name: string;
  note: string;
  icon?: string;
  icon_url?: string;
  pinned?: boolean;
  tone?: Tone;
  badge?: string;
  link: ServiceLink;
  status: HealthStatus;
  http_status?: number;
  latency_ms?: number;
  error?: string;
  fields: ExtractedField[];
  actions: ActionView[];
  has_data: boolean;
}

export interface GroupView {
  id: string;
  title: string;
  kind?: GroupKind;
  tab?: string;
  zone?: string;
  tone?: Tone;
  badge?: string;
  services: ServiceView[];
}

export interface Summary {
  total: number;
  monitored: number;
  ok: number;
  degraded: number;
  down: number;
}

export interface DockView {
  title: string;
  checked_at_unix: number;
  summary: Summary;
  groups: GroupView[];
}

export interface SourceCapture {
  name: string;
  url: string;
  ok: boolean;
  http_status?: number;
  latency_ms: number;
  error?: string;
  json?: unknown;
  text?: string;
}

export interface ServiceDataView {
  service: ServiceView;
  checked_at_unix: number;
  health_url?: string;
  sources: SourceCapture[];
}

export interface ActionResult {
  ok: boolean;
  http_status?: number;
  message: string;
  service: ServiceView;
}

export function statusLabel(status: HealthStatus): string {
  switch (status) {
    case "ok":
      return "稼働";
    case "degraded":
      return "注意";
    case "down":
      return "停止";
    case "pending":
      return "確認中";
    case "unmonitored":
      return "";
  }
}

export function statusBadgeClass(status: HealthStatus): string {
  switch (status) {
    case "ok":
      return "badge badge-ok";
    case "degraded":
      return "badge badge-warn";
    case "down":
      return "badge badge-danger";
    default:
      return "badge badge-muted";
  }
}

export async function fetchJson<T>(
  url: string,
  init?: RequestInit,
): Promise<T> {
  const response = await fetch(url, init);
  if (!response.ok) {
    throw new Error(`${response.status} ${response.statusText}`.trim());
  }
  return (await response.json()) as T;
}

export function fetchDock(signal?: AbortSignal): Promise<DockView> {
  return fetchJson<DockView>("/api/dock", { signal });
}

export function refreshDock(): Promise<DockView> {
  return fetchJson<DockView>("/api/refresh", { method: "POST" });
}

export function fetchServiceData(
  id: string,
  signal?: AbortSignal,
): Promise<ServiceDataView> {
  return fetchJson<ServiceDataView>(
    `/api/services/${encodeURIComponent(id)}/data`,
    { signal },
  );
}

export function runServiceAction(
  id: string,
  actionId: string,
): Promise<ActionResult> {
  return fetchJson<ActionResult>(
    `/api/services/${encodeURIComponent(id)}/actions/${encodeURIComponent(actionId)}`,
    { method: "POST" },
  );
}
