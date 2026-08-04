import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useToastStore } from '../../store/toastStore';

export function useNexusAuth() {
  const { push, update, dismiss } = useToastStore();

  const login = async () => {
    const toastId = push('loading', 'Connecting to Nexus Mods...');

    const unlisten = await listen<string>('nexus-auth-status', (event) => {
      if (event.payload === 'awaiting-browser') {
        update(toastId, {
          title: 'Waiting for authorization',
          description: 'Complete login in your browser, then return here.',
        });
      }
    });

    try {
      await invoke<string>('nexus_login');
      dismiss(toastId);
      push('success', 'Nexus Mods connected', 'API key saved securely.');
    } catch (err) {
      dismiss(toastId);
      push('error', 'Login failed', String(err));
    } finally {
      unlisten();
    }
  };

  return { login };
}