import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Home from "./Home.svelte";
import type { ActionResult, DockView } from "../lib/api";

const LEGACY_DOCK: DockView = {
  title: "Home Dock",
  checked_at_unix: 1_764_400_000,
  summary: { total: 3, monitored: 2, ok: 1, degraded: 0, down: 1 },
  groups: [
    {
      id: "agent-hub",
      title: "Agent Hub",
      services: [
        {
          id: "video-desk",
          name: "Video Desk",
          note: "動画・静止画の生成",
          icon: "film",
          link: { host: "agent-hub", port: 5018 },
          status: "ok",
          http_status: 200,
          latency_ms: 4,
          fields: [
            { label: "生成中", value: "1" },
            { label: "待機", value: "3" },
          ],
          actions: [],
          has_data: true,
        },
        {
          id: "comfyui",
          name: "ComfyUI",
          note: "動画生成エンジン",
          icon: "cpu",
          link: { host: "agent-hub", port: 8188 },
          status: "down",
          error: "接続できません",
          fields: [],
          actions: [{ id: "free", label: "メモリ解放" }],
          has_data: true,
        },
      ],
    },
    {
      id: "tailnet",
      title: "Tailscale",
      services: [
        {
          id: "youtube",
          name: "YouTube Feed",
          note: "購読チャンネルの新着",
          icon: "play",
          link: { href: "https://youtube.sis.jp/" },
          status: "unmonitored",
          fields: [],
          actions: [],
          has_data: false,
        },
      ],
    },
  ],
};

const STRUCTURED_DOCK: DockView = {
  title: "Home Dock",
  checked_at_unix: 1_764_400_000,
  summary: { total: 5, monitored: 4, ok: 3, degraded: 0, down: 1 },
  groups: [
    {
      id: "studio-main",
      title: "通常スタジオ",
      kind: "studio",
      zone: "main",
      tone: "teal",
      badge: "MAIN",
      services: [
        {
          id: "image-desk",
          name: "Image Desk",
          note: "画像生成",
          icon: "image",
          link: { host: "agent-hub", port: 5020 },
          status: "ok",
          fields: [{ label: "待機", value: "0" }],
          actions: [],
          has_data: true,
        },
      ],
    },
    {
      id: "studio-alt",
      title: "2nd スタジオ",
      kind: "studio",
      zone: "alt",
      tone: "rose",
      badge: "2nd",
      services: [
        {
          id: "image-desk-alt",
          name: "Image Desk 2",
          note: "別区画",
          icon: "image",
          link: { host: "agent-hub", port: 5021 },
          status: "ok",
          fields: [{ label: "待機", value: "0" }],
          actions: [],
          has_data: true,
        },
      ],
    },
    {
      id: "life-apps",
      title: "暮らし",
      kind: "apps",
      tab: "life",
      services: [
        {
          id: "novel",
          name: "Novel",
          note: "小説リーダー",
          icon: "book",
          pinned: true,
          tone: "blue",
          link: { port: 5001 },
          status: "ok",
          fields: [],
          actions: [],
          has_data: false,
        },
        {
          id: "comic",
          name: "Comic",
          note: "漫画ビューア",
          icon: "book",
          link: { port: 5002 },
          status: "unmonitored",
          fields: [],
          actions: [],
          has_data: false,
        },
      ],
    },
    {
      id: "infra",
      title: "GPU 監視",
      kind: "monitor",
      tab: "monitor",
      services: [
        {
          id: "comfyui",
          name: "ComfyUI (5060 Ti)",
          note: "GPU エンジン",
          icon: "cpu",
          link: { host: "agent-hub", port: 8188 },
          status: "down",
          error: "接続できません",
          fields: [{ label: "VRAM空き", value: "11.2 GB" }],
          actions: [{ id: "free", label: "メモリ解放" }],
          has_data: true,
        },
      ],
    },
  ],
};

function mockJsonResponse(body: unknown) {
  return new Response(JSON.stringify(body), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

describe("Home", () => {
  afterEach(() => {
    cleanup();
    window.localStorage.clear();
    vi.restoreAllMocks();
  });

  it("renders legacy groups and filters across services when search is open", async () => {
    vi.spyOn(globalThis, "fetch").mockResolvedValue(
      mockJsonResponse(LEGACY_DOCK),
    );

    render(Home, { props: { searchOpen: true } });

    await waitFor(() => {
      expect(screen.getByText("Video Desk")).toBeTruthy();
    });
    expect(screen.getByText("稼働")).toBeTruthy();
    expect(screen.getByText("停止")).toBeTruthy();
    expect(screen.getByText("生成中")).toBeTruthy();
    expect(screen.getByText("3")).toBeTruthy();
    expect(screen.getByText("接続できません")).toBeTruthy();

    const search = screen.getByLabelText("サービス名で検索");
    await fireEvent.input(search, { target: { value: "youtube" } });
    expect(screen.getByText("YouTube Feed")).toBeTruthy();
    expect(screen.queryByText("Video Desk")).toBeNull();

    await fireEvent.input(search, { target: { value: "no-match-xyz" } });
    expect(screen.getByText("一致するサービスがありません")).toBeTruthy();
  });

  it("renders structured home with zone filter, pinned apps, and monitor actions", async () => {
    const actionReply: ActionResult = {
      ok: true,
      http_status: 200,
      message: "メモリ解放 を実行しました (HTTP 200)",
      service: {
        ...STRUCTURED_DOCK.groups[3].services[0],
        status: "ok",
        error: undefined,
      },
    };
    vi.spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(mockJsonResponse(STRUCTURED_DOCK))
      .mockResolvedValueOnce(mockJsonResponse(actionReply));

    render(Home);

    await waitFor(() => {
      expect(screen.getByText("Image Desk")).toBeTruthy();
    });
    expect(screen.getByText("Image Desk 2")).toBeTruthy();
    expect(screen.getByText("MAIN")).toBeTruthy();
    expect(screen.getByText("2nd")).toBeTruthy();
    expect(screen.getByText("Novel")).toBeTruthy();
    expect(screen.queryByText("ComfyUI (5060 Ti)")).toBeNull();

    await fireEvent.click(screen.getByRole("button", { name: "通常" }));
    expect(screen.getByText("Image Desk")).toBeTruthy();
    expect(screen.queryByText("Image Desk 2")).toBeNull();

    const monitorTabs = screen.getAllByRole("tab", { name: /監視/ });
    await fireEvent.click(monitorTabs[0]);
    expect(screen.getByText("ComfyUI (5060 Ti)")).toBeTruthy();
    expect(screen.getByText("11.2 GB")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "メモリ解放" }));
    await waitFor(() => {
      expect(
        screen.getByText("メモリ解放 を実行しました (HTTP 200)"),
      ).toBeTruthy();
    });
  });

  it("shows error state and retries on button click", async () => {
    const fetchMock = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(new Response("boom", { status: 500 }))
      .mockResolvedValueOnce(mockJsonResponse(LEGACY_DOCK));

    render(Home);

    await waitFor(() => {
      expect(screen.getByRole("alert")).toBeTruthy();
    });

    await fireEvent.click(screen.getByRole("button", { name: "再試行" }));
    await waitFor(() => {
      expect(screen.getByText("Video Desk")).toBeTruthy();
    });
    expect(fetchMock).toHaveBeenCalledTimes(2);
  });

  it("renders tab:home groups below studios without duplicating them in pinned apps", async () => {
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
            {
              id: "home-butler",
              name: "Home Butler",
              note: "家計とToDo連携",
              icon: "sparkles",
              pinned: true,
              tone: "teal",
              link: { port: 5022 },
              status: "ok",
              fields: [],
              actions: [],
              has_data: true,
            },
          ],
        },
        {
          id: "web-services",
          title: "Web サービス",
          kind: "apps",
          tab: "home",
          services: [
            {
              id: "novel",
              name: "Novel",
              note: "小説リーダー",
              icon: "book",
              tone: "blue",
              link: { href: "https://novel.sis.jp/" },
              status: "ok",
              fields: [],
              actions: [],
              has_data: false,
            },
            {
              id: "5ch",
              name: "5ch",
              note: "5ch ビューア",
              icon: "message-square",
              tone: "slate",
              link: { href: "https://5ch.sis.jp/" },
              status: "ok",
              fields: [],
              actions: [],
              has_data: false,
            },
            {
              id: "youtube",
              name: "YouTube Feed",
              note: "購読チャンネルの新着",
              icon: "play",
              tone: "rose",
              link: { href: "https://youtube.sis.jp/" },
              status: "ok",
              fields: [],
              actions: [],
              has_data: false,
            },
          ],
        },
        {
          id: "daily",
          title: "日常・ツール",
          kind: "apps",
          tab: "life",
          services: [
            {
              id: "news",
              name: "News",
              note: "新着まとめ",
              icon: "globe",
              pinned: true,
              tone: "amber",
              link: { href: "https://news.sis.jp/" },
              status: "ok",
              fields: [],
              actions: [],
              has_data: false,
            },
            {
              id: "comic",
              name: "Comic",
              note: "漫画ビューア",
              icon: "book",
              link: { port: 5000 },
              status: "unmonitored",
              fields: [],
              actions: [],
              has_data: false,
            },
          ],
        },
      ],
    };
    vi.spyOn(globalThis, "fetch").mockResolvedValueOnce(
      mockJsonResponse(dockWithHomeGroups),
    );

    const { container } = render(Home);

    await waitFor(() => {
      expect(screen.getByText("家計・タスク管理")).toBeTruthy();
    });
    const headings = [...container.querySelectorAll(".home-section h2")].map(
      (el) => el.textContent,
    );
    expect(headings).toEqual([
      "制作スタジオ",
      "家計・タスク管理",
      "Web サービス",
      "よく使うアプリ",
    ]);
    expect(screen.getAllByText("Home Butler")).toHaveLength(1);
    expect(container.querySelectorAll(".cols-btn")).toHaveLength(1);

    await fireEvent.click(
      screen.getByRole("button", { name: "4列表示に切替" }),
    );
    const pinGrids = [...container.querySelectorAll(".pin-grid")];
    expect(pinGrids).toHaveLength(3);
    expect(pinGrids.every((el) => el.classList.contains("cols-4"))).toBe(true);

    const lifeTabs = screen.getAllByRole("tab", { name: /暮らし/ });
    await fireEvent.click(lifeTabs[0]);
    expect(screen.getByText("家計・タスク管理")).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: /Home Butler をホームにピン留め/ }),
    ).toBeNull();
    expect(
      screen.queryByRole("button", { name: /Novel をホームにピン留め/ }),
    ).toBeNull();
    expect(
      screen.getByRole("button", { name: /Comic をホームにピン留め/ }),
    ).toBeTruthy();
  });

  it("hides dev tab when no tab:dev group exists", async () => {
    vi.spyOn(globalThis, "fetch").mockResolvedValueOnce(
      mockJsonResponse(STRUCTURED_DOCK),
    );

    render(Home);

    await waitFor(() => {
      expect(screen.getByText("Image Desk")).toBeTruthy();
    });
    expect(screen.queryAllByRole("tab", { name: /開発/ })).toHaveLength(0);
    expect(screen.getAllByRole("tab", { name: /暮らし/ })).toHaveLength(2);
  });

  it("shows dev tab, isolates dev groups from life/monitor, and supports pins, search, detail, and keyboard", async () => {
    const dockWithDev: DockView = {
      ...STRUCTURED_DOCK,
      summary: { total: 7, monitored: 6, ok: 5, degraded: 0, down: 1 },
      groups: [
        ...STRUCTURED_DOCK.groups,
        {
          id: "dev-agents",
          title: "開発・エージェント",
          kind: "apps",
          tab: "dev",
          tone: "teal",
          services: [
            {
              id: "agent-talk",
              name: "Agent Talk",
              note: "エージェント対話",
              icon: "terminal",
              pinned: true,
              tone: "teal",
              link: { host: "agent-hub", port: 5002 },
              status: "ok",
              latency_ms: 6,
              fields: [{ label: "セッション", value: "3" }],
              actions: [],
              has_data: true,
            },
            {
              id: "hermes-agent",
              name: "Hermes Agent",
              note: "自律エージェント",
              icon: "cpu",
              tone: "blue",
              link: { host: "agent-hub", port: 5030 },
              status: "ok",
              latency_ms: 9,
              fields: [],
              actions: [],
              has_data: true,
            },
          ],
        },
      ],
    };
    vi.spyOn(globalThis, "fetch").mockResolvedValueOnce(
      mockJsonResponse(dockWithDev),
    );

    render(Home);

    await waitFor(() => {
      expect(screen.getByText("Agent Talk")).toBeTruthy();
    });
    // Home tab shows YAML-pinned Agent Talk but not unpinned Hermes Agent.
    expect(screen.queryByText("Hermes Agent")).toBeNull();

    const devTabs = screen.getAllByRole("tab", { name: /開発/ });
    expect(devTabs).toHaveLength(2);

    // Keyboard ArrowRight from home -> studio -> dev.
    const homeTab = screen.getAllByRole("tab", { name: /ホーム/ })[0];
    await fireEvent.keyDown(homeTab, { key: "ArrowRight" });
    const studioTab = screen.getAllByRole("tab", { name: /制作/ })[0];
    expect(studioTab.getAttribute("aria-selected")).toBe("true");
    await fireEvent.keyDown(studioTab, { key: "ArrowRight" });
    expect(devTabs[0].getAttribute("aria-selected")).toBe("true");

    expect(screen.getByText("開発・エージェント")).toBeTruthy();
    expect(screen.getByText("Agent Talk")).toBeTruthy();
    expect(screen.getByText("Hermes Agent")).toBeTruthy();
    expect(
      screen
        .getByRole("link", { name: "Agent Talk の詳細" })
        .getAttribute("href"),
    ).toBe("/services/agent-talk");

    // Local pin from dev tab appears on home tab.
    await fireEvent.click(
      screen.getByRole("button", { name: "Hermes Agent をホームにピン留め" }),
    );
    await fireEvent.click(homeTab);
    expect(screen.getByText("Hermes Agent")).toBeTruthy();

    // Life and Monitor tabs must not duplicate dev groups.
    await fireEvent.click(screen.getAllByRole("tab", { name: /暮らし/ })[0]);
    expect(screen.queryByText("Agent Talk")).toBeNull();
    expect(screen.queryByText("Hermes Agent")).toBeNull();

    await fireEvent.click(screen.getAllByRole("tab", { name: /監視/ })[0]);
    expect(screen.queryByText("Agent Talk")).toBeNull();
    expect(screen.queryByText("Hermes Agent")).toBeNull();
  });

  it("renders empty state gracefully when tab:dev group has no services", async () => {
    const emptyDevDock: DockView = {
      ...STRUCTURED_DOCK,
      groups: [
        ...STRUCTURED_DOCK.groups,
        {
          id: "dev-empty",
          title: "開発・エージェント",
          kind: "apps",
          tab: "dev",
          services: [],
        },
      ],
    };
    vi.spyOn(globalThis, "fetch").mockResolvedValueOnce(
      mockJsonResponse(emptyDevDock),
    );

    render(Home);

    await waitFor(() => {
      expect(screen.getByText("Image Desk")).toBeTruthy();
    });
    const devTabs = screen.getAllByRole("tab", { name: /開発/ });
    await fireEvent.click(devTabs[0]);
    expect(screen.getByText("開発サービスがありません")).toBeTruthy();
    expect(screen.queryByText("開発・エージェント")).toBeNull();
  });
});
