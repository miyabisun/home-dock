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
});
