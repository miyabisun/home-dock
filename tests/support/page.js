// Stubs /api/dock and /api/services/*/data from sessionStorage during Chromium page tests.
{
  const fetchOfPage = window.fetch.bind(window);
  window.fetch = (input, init) => {
    const asked = new URL(
      input instanceof Request ? input.url : String(input),
      location.href,
    );
    const dock = sessionStorage.getItem("test:dock");
    if (dock !== null && (asked.pathname === "/api/dock" || asked.pathname === "/api/refresh")) {
      return Promise.resolve(
        new Response(dock, { headers: { "Content-Type": "application/json" } }),
      );
    }
    const detail = sessionStorage.getItem(`test:detail:${asked.pathname}`);
    if (detail !== null) {
      return Promise.resolve(
        new Response(detail, { headers: { "Content-Type": "application/json" } }),
      );
    }
    return fetchOfPage(input, init);
  };
}
