export interface ServiceLink {
  href?: string;
  host?: string;
  port?: number;
  https_port?: number;
}

export interface ResolvedLink {
  url: string;
  label: string;
}

/**
 * Resolves a service's browser URL and display label from the current page's
 * hostname and protocol so LAN IP, `.local` mDNS, and Tailscale MagicDNS
 * visitors each stay on their own network path.
 */
export function resolveServiceLink(
  link: ServiceLink,
  locationHost: string,
  locationProtocol: string,
): ResolvedLink {
  if (link.href) {
    let label = link.href;
    try {
      const parsed = new URL(link.href);
      label = parsed.host + (parsed.pathname === "/" ? "" : parsed.pathname);
    } catch {
      // Keep raw href when URL parsing fails.
    }
    return { url: link.href, label };
  }

  const targetHost = hostFor(link.host, locationHost);
  const useHttps = locationProtocol === "https:" && link.https_port != null;
  const port = useHttps ? link.https_port! : (link.port ?? 80);
  const scheme = useHttps ? "https" : "http";
  const defaultPort = useHttps ? 443 : 80;
  const portSuffix = port === defaultPort ? "" : `:${port}`;
  const url = `${scheme}://${targetHost}${portSuffix}/`;
  const label = link.host
    ? `${link.host}${portSuffix}`
    : portSuffix || targetHost;
  return { url, label };
}

function hostFor(target: string | undefined, currentHost: string): string {
  if (!target) {
    return currentHost;
  }
  if (/^[\d.]+$|^\[|:/.test(currentHost) || !currentHost) {
    return target;
  }
  return currentHost.replace(/^[^.]+/, target);
}
