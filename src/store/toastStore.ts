import { create } from 'zustand';

export type ToastVariant = 'success' | 'error' | 'info' | 'loading';

export interface ToastMessage {
  id: string;
  variant: ToastVariant;
  title: string;
  description?: string;
  createdAt: number;
}

interface ToastState {
  toasts: ToastMessage[];
  push: (variant: ToastVariant, title: string, description?: string) => string;
  dismiss: (id: string) => void;
  update: (id: string, patch: Partial<Omit<ToastMessage, 'id'>>) => void;
}

const AUTO_DISMISS_MS: Record<ToastVariant, number | null> = {
  success: 4000,
  info: 4000,
  error: 8000,
  loading: null, // stays until explicitly updated/dismissed
};

export const useToastStore = create<ToastState>((set, get) => ({
  toasts: [],

  push: (variant, title, description) => {
    const id = crypto.randomUUID();
    set((s) => ({
      toasts: [...s.toasts, { id, variant, title, description, createdAt: Date.now() }],
    }));

    const ttl = AUTO_DISMISS_MS[variant];
    if (ttl !== null) {
      setTimeout(() => get().dismiss(id), ttl);
    }
    return id;
  },

  dismiss: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),

  update: (id, patch) =>
    set((s) => ({
      toasts: s.toasts.map((t) => (t.id === id ? { ...t, ...patch } : t)),
    })),
}));