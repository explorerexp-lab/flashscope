import type { SummaryVerdict } from '../types/flashscope';

export function formatBytesDecimal(bytes: number): string {
  if (bytes >= 1_000_000_000_000) {
    return `${(bytes / 1_000_000_000_000).toFixed(2)} TB`;
  }
  if (bytes >= 1_000_000_000) {
    return `${(bytes / 1_000_000_000).toFixed(2)} GB`;
  }
  if (bytes >= 1_000_000) {
    return `${(bytes / 1_000_000).toFixed(2)} MB`;
  }
  return `${bytes} B`;
}

export function formatBytesBinary(bytes: number): string {
  if (bytes >= 1024 ** 4) {
    return `${(bytes / 1024 ** 4).toFixed(2)} TiB`;
  }
  if (bytes >= 1024 ** 3) {
    return `${(bytes / 1024 ** 3).toFixed(2)} GiB`;
  }
  if (bytes >= 1024 ** 2) {
    return `${(bytes / 1024 ** 2).toFixed(2)} MiB`;
  }
  return `${bytes} B`;
}

export function verdictLabel(verdict: SummaryVerdict): string {
  switch (verdict) {
    case 'passed_scope':
      return 'Passed Scope';
    case 'unsafe':
      return 'Unsafe';
    case 'attention':
      return 'Attention';
    case 'incomplete':
      return 'Incomplete';
    case 'unknown':
      return 'Unknown';
  }
}

export function verdictColors(verdict: SummaryVerdict): {
  text: string;
  bg: string;
} {
  switch (verdict) {
    case 'passed_scope':
      return { text: 'var(--status-verified)', bg: 'var(--status-verified-soft)' };
    case 'unsafe':
      return { text: 'var(--status-unsafe)', bg: 'var(--status-unsafe-soft)' };
    case 'attention':
      return { text: 'var(--status-warning)', bg: 'var(--status-warning-soft)' };
    case 'incomplete':
      return { text: 'var(--status-warning)', bg: 'var(--status-warning-soft)' };
    case 'unknown':
      return { text: 'var(--status-unknown)', bg: 'var(--status-unknown-soft)' };
  }
}
