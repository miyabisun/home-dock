import { waitFor } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";

import { initRouter, navigate, router } from "./router.svelte";
import { matchRoute } from "./routes";

describe("matchRoute", () => {
  it("maps / to the home route", () => {
    expect(matchRoute("/")).toEqual({ index: 0, params: {} });
  });

  it("maps /services/:id to the detail route with its id", () => {
    expect(matchRoute("/services/video-desk")).toEqual({
      index: 1,
      params: { id: "video-desk" },
    });
  });

  it("normalizes unknown paths to home", () => {
    expect(matchRoute("/no/such/page")).toEqual({ index: 0, params: {} });
  });
});

describe("router", () => {
  afterEach(() => {
    window.history.replaceState(null, "", "/");
  });

  it("navigate() pushes history and updates the route state", () => {
    const teardown = initRouter();

    navigate("/services/video-desk");

    expect(window.location.pathname).toBe("/services/video-desk");
    expect(router.index).toBe(1);
    expect(router.params.id).toBe("video-desk");
    teardown();
  });

  it("the browser back button returns to the previous route", async () => {
    const teardown = initRouter();
    window.history.replaceState(null, "", "/");
    navigate("/services/video-desk");

    window.history.back();

    await waitFor(() => expect(router.index).toBe(0));
    expect(window.location.pathname).toBe("/");
    teardown();
  });

  it("intercepts clicks on internal links", () => {
    const teardown = initRouter();
    const anchor = document.createElement("a");
    anchor.href = "/services/comfyui";
    anchor.textContent = "card";
    document.body.appendChild(anchor);

    anchor.click();

    expect(window.location.pathname).toBe("/services/comfyui");
    expect(router.index).toBe(1);
    anchor.remove();
    teardown();
  });

  // Records whether the router took the click, then stops jsdom's own
  // navigation, which it does not implement.
  function clickOutcome(anchor: HTMLAnchorElement): boolean {
    let prevented = false;
    const record = (event: Event) => {
      prevented = event.defaultPrevented;
      event.preventDefault();
    };
    window.addEventListener("click", record);
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.removeEventListener("click", record);
    return prevented;
  }

  it("leaves download links to the browser", () => {
    const teardown = initRouter();
    const anchor = document.createElement("a");
    anchor.href = "/services/comfyui";
    anchor.download = "";

    expect(clickOutcome(anchor)).toBe(false);
    expect(window.location.pathname).toBe("/");
    teardown();
  });

  it("leaves links to server paths such as /api/ to the browser", () => {
    const teardown = initRouter();
    const anchor = document.createElement("a");
    anchor.href = "/api/items?format=csv";

    expect(clickOutcome(anchor)).toBe(false);
    expect(window.location.pathname).toBe("/");
    teardown();
  });
});
