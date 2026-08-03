// src/state.ts
import { create } from 'zustand';

interface AppState {
  gameRoot: string | null;
  setGameRoot: (path: string | null) => void;
}

export const useAppState = create<AppState>((set) => ({
  gameRoot: null,
  setGameRoot: (path) => set({ gameRoot: path }),
}));