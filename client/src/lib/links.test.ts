import { describe, expect, it } from "vitest";
import { resolveServiceLink } from "./links";

describe("resolveServiceLink", () => {
  it("keeps fixed external URLs and strips scheme for label", () => {
    expect(
      resolveServiceLink(
        { href: "https://youtube.sis.jp/" },
        "homeserver.local",
        "http:",
      ),
    ).toEqual({
      url: "https://youtube.sis.jp/",
      label: "youtube.sis.jp",
    });
  });

  it("stays on the current hostname for same-host services", () => {
    expect(
      resolveServiceLink({ port: 5000 }, "192.168.1.100", "http:"),
    ).toEqual({
      url: "http://192.168.1.100:5000/",
      label: ":5000",
    });
    expect(
      resolveServiceLink({ port: 5000 }, "homeserver.tail.ts.net", "https:"),
    ).toEqual({
      url: "http://homeserver.tail.ts.net:5000/",
      label: ":5000",
    });
  });

  it("rewrites only the leading hostname label for sibling hosts on named domains", () => {
    expect(
      resolveServiceLink(
        { host: "agent-hub", port: 5018 },
        "homeserver.local",
        "http:",
      ),
    ).toEqual({
      url: "http://agent-hub.local:5018/",
      label: "agent-hub:5018",
    });
    expect(
      resolveServiceLink(
        { host: "agent-hub", port: 5002, https_port: 8443 },
        "homeserver.tail.ts.net",
        "https:",
      ),
    ).toEqual({
      url: "https://agent-hub.tail.ts.net:8443/",
      label: "agent-hub:8443",
    });
  });

  it("uses the short MagicDNS host name when opened by IP", () => {
    expect(
      resolveServiceLink(
        { host: "agent-hub", port: 5018 },
        "192.168.1.100",
        "http:",
      ),
    ).toEqual({
      url: "http://agent-hub:5018/",
      label: "agent-hub:5018",
    });
  });
});
