import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Detail from "./Detail.svelte";
import type { ActionResult, ServiceDataView } from "../lib/api";

const SAMPLE_DETAIL: ServiceDataView = {
  checked_at_unix: 1_764_400_000,
  health_url: "http://127.0.0.1:8188/system_stats",
  service: {
    id: "comfyui",
    name: "ComfyUI",
    note: "RTX 5060 Ti 動画エンジン",
    icon: "cpu",
    link: { host: "agent-hub", port: 8188 },
    status: "ok",
    http_status: 200,
    latency_ms: 9,
    fields: [{ label: "RAM空き", value: "36.0 GB" }],
    actions: [{ id: "free", label: "メモリ解放" }],
    has_data: true,
  },
  sources: [
    {
      name: "system_stats",
      url: "http://127.0.0.1:8188/system_stats",
      ok: true,
      http_status: 200,
      latency_ms: 9,
      json: { system: { comfyui_version: "0.45.4" } },
    },
  ],
};

describe("Detail", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("displays metrics, raw JSON payloads, and executes actions", async () => {
    const actionReply: ActionResult = {
      ok: true,
      http_status: 200,
      message: "メモリ解放 を実行しました (HTTP 200)",
      service: SAMPLE_DETAIL.service,
    };
    const fetchMock = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(
        new Response(JSON.stringify(SAMPLE_DETAIL), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        }),
      )
      .mockResolvedValueOnce(
        new Response(JSON.stringify(actionReply), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        }),
      )
      .mockResolvedValueOnce(
        new Response(JSON.stringify(SAMPLE_DETAIL), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        }),
      );

    render(Detail, { id: "comfyui" });

    await waitFor(() => {
      expect(screen.getByText("36.0 GB")).toBeTruthy();
    });
    expect(screen.getByText(/"comfyui_version": "0\.45\.4"/)).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "メモリ解放" }));
    await waitFor(() => {
      expect(
        screen.getByText("メモリ解放 を実行しました (HTTP 200)"),
      ).toBeTruthy();
    });
    expect(fetchMock).toHaveBeenCalledWith(
      "/api/services/comfyui/actions/free",
      {
        method: "POST",
      },
    );
  });
});
