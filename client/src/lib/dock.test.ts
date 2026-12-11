import { describe, expect, it } from "vitest";
import type { DockView, GroupView, ServiceView } from "./api";
import {
  availableZones,
  groupsForTab,
  hasMonitorAlert,
  hasStructuredLayout,
  homeGroups,
  pinnedServices,
  resolveGroupTab,
  resolveGroupTone,
  resolveServiceTone,
  searchDock,
  studioGroups,
  TABS,
  visibleTabs,
} from "./dock";

function svc(overrides: Partial<ServiceView> & { id: string }): ServiceView {
  return {
    name: overrides.id,
    note: "",
    link: { port: 8080 },
    status: "ok",
    fields: [],
    actions: [],
    has_data: false,
    ...overrides,
  };
}

const STRUCTURED_DOCK: DockView = {
  title: "Home Dock",
  checked_at_unix: 100,
  summary: { total: 5, monitored: 3, ok: 2, degraded: 0, down: 1 },
  groups: [
    {
      id: "studio-main",
      title: "通常スタジオ",
      kind: "studio",
      zone: "main",
      tone: "teal",
      badge: "MAIN",
      services: [svc({ id: "image-desk", name: "Image Desk" })],
    },
    {
      id: "studio-alt",
      title: "2nd スタジオ",
      kind: "studio",
      zone: "alt",
      tone: "rose",
      badge: "2nd",
      services: [svc({ id: "image-desk-alt", name: "Image Desk 2" })],
    },
    {
      id: "apps",
      title: "暮らし",
      kind: "apps",
      tab: "life",
      services: [
        svc({ id: "novel", name: "Novel", pinned: true, tone: "blue" }),
        svc({ id: "comic", name: "Comic", status: "unmonitored" }),
      ],
    },
    {
      id: "infra",
      title: "GPU 監視",
      kind: "monitor",
      tab: "monitor",
      services: [
        svc({
          id: "comfy",
          name: "ComfyUI",
          status: "down",
          actions: [{ id: "free", label: "メモリ解放" }],
        }),
      ],
    },
  ],
};

describe("dock view helpers", () => {
  it("resolves default tabs and tones from group metadata", () => {
    const gStudio: GroupView = {
      id: "s",
      title: "S",
      kind: "studio",
      zone: "alt",
      services: [],
    };
    const gMonitor: GroupView = {
      id: "m",
      title: "M",
      kind: "monitor",
      services: [],
    };
    const gApps: GroupView = { id: "a", title: "A", services: [] };

    expect(resolveGroupTab(gStudio)).toBe("studio");
    expect(resolveGroupTab(gMonitor)).toBe("monitor");
    expect(resolveGroupTab(gApps)).toBe("life");
    expect(resolveGroupTone(gStudio)).toBe("rose");
    expect(resolveServiceTone(svc({ id: "x" }), gStudio)).toBe("rose");
    expect(resolveServiceTone(svc({ id: "x", tone: "amber" }), gStudio)).toBe(
      "amber",
    );
  });

  it("filters studio groups by zone and collects pinned services", () => {
    expect(availableZones(STRUCTURED_DOCK.groups)).toEqual(["main", "alt"]);
    expect(studioGroups(STRUCTURED_DOCK, "all").map((g) => g.id)).toEqual([
      "studio-main",
      "studio-alt",
    ]);
    expect(studioGroups(STRUCTURED_DOCK, "main").map((g) => g.id)).toEqual([
      "studio-main",
    ]);
    expect(studioGroups(STRUCTURED_DOCK, "alt").map((g) => g.id)).toEqual([
      "studio-alt",
    ]);

    const pins = pinnedServices(STRUCTURED_DOCK, new Set(["comic"]));
    expect(pins.map((p) => p.service.id)).toEqual(["novel", "comic"]);
  });

  it("extracts tab:home groups in order and excludes them from pinned apps", () => {
    const dockWithHomeGroups: DockView = {
      ...STRUCTURED_DOCK,
      groups: [
        STRUCTURED_DOCK.groups[0],
        {
          id: "home-life",
          title: "家計・タスク管理",
          kind: "apps",
          tab: "home",
          services: [
            svc({ id: "home-butler", name: "Home Butler", pinned: true }),
            svc({ id: "todo", name: "ToDo" }),
          ],
        },
        {
          id: "empty-home",
          title: "空の束",
          kind: "apps",
          tab: "home",
          services: [],
        },
        {
          id: "web-services",
          title: "Web サービス",
          kind: "apps",
          tab: "home",
          services: [svc({ id: "novel", name: "Novel" })],
        },
        {
          id: "daily",
          title: "日常・ツール",
          kind: "apps",
          tab: "life",
          services: [svc({ id: "news", name: "News", pinned: true })],
        },
      ],
    };

    expect(homeGroups(dockWithHomeGroups).map((g) => g.id)).toEqual([
      "home-life",
      "web-services",
    ]);
    expect(
      pinnedServices(dockWithHomeGroups, new Set(["todo"])).map(
        (p) => p.service.id,
      ),
    ).toEqual(["news"]);
    expect(
      groupsForTab(dockWithHomeGroups, "life", "all").map((g) => g.id),
    ).toEqual(["home-life", "empty-home", "web-services", "daily"]);
  });

  it("separates tabs and searches across every tab", () => {
    expect(
      groupsForTab(STRUCTURED_DOCK, "life", "all").map((g) => g.id),
    ).toEqual(["apps"]);
    expect(
      groupsForTab(STRUCTURED_DOCK, "monitor", "all").map((g) => g.id),
    ).toEqual(["infra"]);
    expect(hasMonitorAlert(STRUCTURED_DOCK.summary)).toBe(true);
    expect(
      searchDock(STRUCTURED_DOCK, "comfy").flatMap((g) =>
        g.services.map((s) => s.id),
      ),
    ).toEqual(["comfy"]);
    expect(
      searchDock(STRUCTURED_DOCK, "2nd").flatMap((g) =>
        g.services.map((s) => s.id),
      ),
    ).toEqual(["image-desk-alt"]);
  });

  it("detects legacy dock configurations without structured layout fields", () => {
    const legacy: DockView = {
      title: "Legacy",
      checked_at_unix: 1,
      summary: { total: 1, monitored: 1, ok: 1, degraded: 0, down: 0 },
      groups: [{ id: "g", title: "G", services: [svc({ id: "a" })] }],
    };
    expect(hasStructuredLayout(legacy, new Set())).toBe(false);
    expect(hasStructuredLayout(STRUCTURED_DOCK, new Set())).toBe(true);
  });

  it("isolates tab:dev groups, hides dev tab when absent, and preserves pins and search", () => {
    expect(TABS.map((t) => t.id)).toEqual([
      "home",
      "studio",
      "dev",
      "life",
      "monitor",
    ]);
    expect(visibleTabs(STRUCTURED_DOCK).map((t) => t.id)).toEqual([
      "home",
      "studio",
      "life",
      "monitor",
    ]);

    const dockWithDev: DockView = {
      ...STRUCTURED_DOCK,
      groups: [
        ...STRUCTURED_DOCK.groups,
        {
          id: "dev-agents",
          title: "開発・エージェント",
          kind: "apps",
          tab: "dev",
          tone: "teal",
          services: [
            svc({
              id: "agent-talk",
              name: "Agent Talk",
              note: "エージェント対話",
              pinned: true,
              has_data: true,
            }),
            svc({
              id: "hermes-agent",
              name: "Hermes Agent",
              note: "自律エージェント",
              status: "ok",
              has_data: true,
            }),
          ],
        },
        {
          id: "dev-empty",
          title: "空の開発グループ",
          kind: "apps",
          tab: "dev",
          services: [],
        },
      ],
    };

    expect(resolveGroupTab(dockWithDev.groups[4])).toBe("dev");
    expect(visibleTabs(dockWithDev).map((t) => t.id)).toEqual([
      "home",
      "studio",
      "dev",
      "life",
      "monitor",
    ]);
    expect(groupsForTab(dockWithDev, "dev", "all").map((g) => g.id)).toEqual([
      "dev-agents",
    ]);
    expect(groupsForTab(dockWithDev, "life", "all").map((g) => g.id)).toEqual([
      "apps",
    ]);
    expect(
      groupsForTab(dockWithDev, "monitor", "all").map((g) => g.id),
    ).toEqual(["infra"]);
    expect(groupsForTab(dockWithDev, "studio", "all").map((g) => g.id)).toEqual(
      ["studio-main", "studio-alt"],
    );

    expect(
      pinnedServices(dockWithDev, new Set(["hermes-agent"])).map(
        (p) => p.service.id,
      ),
    ).toEqual(["novel", "agent-talk", "hermes-agent"]);

    expect(
      searchDock(dockWithDev, "hermes").flatMap((g) =>
        g.services.map((s) => s.id),
      ),
    ).toEqual(["hermes-agent"]);

    // Fallback monitor tab (no explicit monitor group) must not duplicate tab:dev services.
    const noMonitorDock: DockView = {
      ...dockWithDev,
      groups: dockWithDev.groups.filter((g) => g.kind !== "monitor"),
    };
    expect(
      groupsForTab(noMonitorDock, "monitor", "all").map((g) => g.id),
    ).not.toContain("dev-agents");

    // Empty tab:dev group still exposes the dev tab but yields zero rendered groups.
    const emptyDevDock: DockView = {
      ...STRUCTURED_DOCK,
      groups: [
        ...STRUCTURED_DOCK.groups,
        {
          id: "dev-empty",
          title: "空の開発グループ",
          kind: "apps",
          tab: "dev",
          services: [],
        },
      ],
    };
    expect(visibleTabs(emptyDevDock).map((t) => t.id)).toContain("dev");
    expect(groupsForTab(emptyDevDock, "dev", "all")).toEqual([]);
  });
});
