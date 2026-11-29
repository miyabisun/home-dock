import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Home from "./Home.svelte";
import type { DockView } from "../lib/api";

const SAMPLE_DOCK: DockView = {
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

describe("Home", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("renders groups, health badges, metrics, and filters by search", async () => {
    vi.spyOn(globalThis, "fetch").mockResolvedValue(
      new Response(JSON.stringify(SAMPLE_DOCK), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      }),
    );

    render(Home);

    await waitFor(() => {
      expect(screen.getByText("Video Desk")).toBeTruthy();
    });
    expect(screen.getByText("1/2 稼働")).toBeTruthy();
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

  it("shows error state and retries on button click", async () => {
    const fetchMock = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(new Response("boom", { status: 500 }))
      .mockResolvedValueOnce(
        new Response(JSON.stringify(SAMPLE_DOCK), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        }),
      );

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
