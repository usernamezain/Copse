const SECRET_PATTERN =
  /(sk-[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{20,}|eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}|Bearer\s+[A-Za-z0-9._-]{16,})/g;

export function maskSecretPreview(
  text: string,
  enabled: boolean,
  customPrefixes = '',
): string {
  if (!enabled) return text;
  const trimmed = text.trim();

  const prefixes = customPrefixes
    .split(/\r?\n/)
    .map((p) => p.trim())
    .filter(Boolean);
  for (const prefix of prefixes) {
    if (trimmed.startsWith(prefix) && trimmed.length > prefix.length + 4) {
      return `${prefix}••••••••${trimmed.slice(-4)}`;
    }
  }

  if (SECRET_PATTERN.test(trimmed)) {
    return trimmed.replace(SECRET_PATTERN, (m) => {
      if (m.length <= 10) return '••••••••';
      return `${m.slice(0, 4)}••••••••${m.slice(-4)}`;
    });
  }
  if (!/\s/.test(trimmed) && trimmed.length >= 28 && /[A-Za-z]/.test(trimmed) && /\d/.test(trimmed)) {
    return `${trimmed.slice(0, 4)}••••••••${trimmed.slice(-4)}`;
  }
  return text;
}
