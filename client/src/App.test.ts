import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import App from "./App.svelte";

describe("App", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    window.localStorage.clear();
    window.history.replaceState(null, "", "/");
  });

  it("renders the header summary pill, search toggle, and dock list", async () => {
    vi.spyOn(globalThis, "fetch").mockResolvedValue(
      new Response(
        JSON.stringify({
          title: "Home Dock",
          checked_at_unix: 100,
          summary: { total: 1, monitored: 1, ok: 1, degraded: 0, down: 0 },
          groups: [
            {
              id: "g",
              title: "Home Server",
              services: [
                {
                  id: "todo",
                  name: "ToDo",
                  note: "作業リスト",
                  link: { port: 5009 },
                  status: "ok",
                  latency_ms: 2,
                  fields: [],
                  actions: [],
                  has_data: true,
                },
              ],
            },
          ],
        }),
        { status: 200, headers: { "Content-Type": "application/json" } },
      ),
    );

    render(App);

    await waitFor(() => {
      expect(screen.getByText("ToDo")).toBeTruthy();
    });
    expect(screen.getByRole("link", { name: "Home Dock" })).toBeTruthy();
    expect(screen.getByText("1/1 稼働")).toBeTruthy();
    expect(screen.queryByLabelText("サービス名で検索")).toBeNull();

    await fireEvent.click(
      screen.getByRole("button", { name: "サービスを検索" }),
    );
    expect(screen.getByLabelText("サービス名で検索")).toBeTruthy();
  });
});
