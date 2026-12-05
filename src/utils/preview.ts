const HEX_COLOR_RE = /^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/;
const FUNC_COLOR_RE = /^(?:rgb|rgba|hsl|hsla)\(\s*[^)]+\s*\)$/i;

/**
 * Returns a valid CSS color string when the trimmed text is a standalone color literal,
 * or null otherwise.
 */
export function extractColorSwatch(text: string | null | undefined): string | null {
  if (!text) return null;
  const trimmed = text.trim();
  if (trimmed.length === 0 || trimmed.length > 48 || trimmed.includes('\n')) return null;
  if (HEX_COLOR_RE.test(trimmed) || FUNC_COLOR_RE.test(trimmed)) {
    return trimmed;
  }
  return null;
}

/**
 * Returns the hostname (without leading www.) when the trimmed text is an http(s) URL,
 * or null otherwise.
 */
export function extractUrlDomain(text: string | null | undefined): string | null {
  if (!text) return null;
  const trimmed = text.trim();
  if (!/^https?:\/\/\S+$/i.test(trimmed)) return null;
  try {
    const url = new URL(trimmed);
    return url.hostname.replace(/^www\./i, '') || null;
  } catch {
    return null;
  }
}
