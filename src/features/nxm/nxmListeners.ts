import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { useToastStore } from '../../store/toastStore';

export async function registerNxmListeners(): Promise<UnlistenFn> {
  const { push } = useToastStore.getState();

  const unlistenStart = await listen<{ mod_id: number; file_id: number }>(
    'nxm-download-started',
    (e) => push('loading', `Downloading mod file (${e.payload.file_id})...`)
  );

  const unlistenComplete = await listen<string>('nxm-download-complete', (e) =>
    push('success', 'Update installed', e.payload)
  );

  const unlistenError = await listen<string>('nxm-download-error', (e) =>
    push('error', 'Download failed', e.payload)
  );

  return () => {
    unlistenStart();
    unlistenComplete();
    unlistenError();
  };
}