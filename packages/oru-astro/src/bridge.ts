export type OruTheme = 'light' | 'dark';

export interface OruGuestBridgeV1 {
  readonly version: '1.0';
  readonly isViewer: boolean;
  getTheme(): Promise<OruTheme>;
  onThemeChange(cb: (theme: OruTheme) => void): () => void;
  getState<T = unknown>(key: string): Promise<T | null>;
  setState<T = unknown>(key: string, value: T): Promise<void>;
  deleteState(key: string): Promise<void>;
  reportProgress(progress: { route: string; percent?: number; anchor?: string }): Promise<void>;
}

declare global {
  interface Window {
    oru?: OruGuestBridgeV1;
  }
}

/**
 * Returns the active `window.oru` capability bridge inside Oru Viewer, or a transparent
 * `localStorage`-backed fallback when opened in a standard browser or standalone `--single-html`.
 */
export function getOruBridge(bookNamespace = 'default'): OruGuestBridgeV1 {
  if (typeof window !== 'undefined' && window.oru && window.oru.version === '1.0') {
    return window.oru;
  }

  const prefix = `oru:${bookNamespace}:`;
  return {
    version: '1.0',
    isViewer: false,
    async getTheme(): Promise<OruTheme> {
      if (typeof window === 'undefined') return 'light';
      const attr = document.documentElement.getAttribute('data-theme');
      if (attr === 'dark' || attr === 'light') return attr;
      return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    },
    onThemeChange(cb: (theme: OruTheme) => void): () => void {
      if (typeof window === 'undefined') return () => {};
      const mq = window.matchMedia('(prefers-color-scheme: dark)');
      const handler = (ev: MediaQueryListEvent) => cb(ev.matches ? 'dark' : 'light');
      mq.addEventListener('change', handler);
      return () => mq.removeEventListener('change', handler);
    },
    async getState<T = unknown>(key: string): Promise<T | null> {
      if (typeof window === 'undefined') return null;
      const raw = window.localStorage.getItem(prefix + key);
      if (raw === null) return null;
      try {
        return JSON.parse(raw) as T;
      } catch {
        return null;
      }
    },
    async setState<T = unknown>(key: string, value: T): Promise<void> {
      if (typeof window === 'undefined') return;
      window.localStorage.setItem(prefix + key, JSON.stringify(value));
    },
    async deleteState(key: string): Promise<void> {
      if (typeof window === 'undefined') return;
      window.localStorage.removeItem(prefix + key);
    },
    async reportProgress(progress): Promise<void> {
      if (typeof window === 'undefined') return;
      window.localStorage.setItem(prefix + '__progress', JSON.stringify(progress));
    },
  };
}
