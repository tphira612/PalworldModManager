import { useToastStore, ToastVariant } from '../store/toastStore';

const VARIANT_STYLES: Record<ToastVariant, string> = {
  success: 'bg-emerald-600 border-emerald-400',
  error: 'bg-red-600 border-red-400',
  info: 'bg-blue-600 border-blue-400',
  loading: 'bg-slate-700 border-slate-500',
};

export function ToastBanner() {
  const { toasts, dismiss } = useToastStore();

  return (
    <div className="fixed bottom-4 right-4 z-50 flex flex-col gap-2 w-80">
      {toasts.map((t) => (
        <div
          key={t.id}
          className={`rounded-lg border px-4 py-3 text-white shadow-lg ${VARIANT_STYLES[t.variant]}`}
        >
          <div className="flex items-start justify-between gap-2">
            <div>
              <p className="font-medium text-sm">{t.title}</p>
              {t.description && <p className="text-xs opacity-90 mt-0.5">{t.description}</p>}
            </div>
            {t.variant !== 'loading' && (
              <button onClick={() => dismiss(t.id)} className="text-white/70 hover:text-white text-xs">
                ✕
              </button>
            )}
          </div>
        </div>
      ))}
    </div>
  );
}