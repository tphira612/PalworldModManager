import { GameRootPicker } from "./features/settings/GameRootPicker";
import { ModLibrary } from "./features/library/ModLibrary";
import { ApiKeyInput } from "./features/settings/ApiKeyInput";
import { ToastBanner } from "./components/ToastBanner";
import { useEffect } from "react";
import { registerNxmListeners } from "./features/nxm/nxmListeners";

import "./App.css";

function App() {
  useEffect(() => {
    let cleanup: (() => void) | undefined;
    registerNxmListeners().then((fn) => {
      cleanup = fn;
    });
    return () => cleanup?.();
  }, []);

  return (
    <main className="app-shell">
      <section className="dashboard-shell">
        <div className="hero-copy">
          <p className="eyebrow">Palworld Mod Manager</p>
          <h1>Install, organize, and keep your mods in sync.</h1>
          <p className="hero-subtitle">
            Connect your Nexus account, point to your Palworld install, and manage your mod library from one polished place.
          </p>
        </div>

        <div className="dashboard-grid">
          <div className="dashboard-main">
            <div className="dashboard-header">
              <div>
                <p className="eyebrow">Dashboard</p>
                <h2>Your installed mods</h2>
              </div>
            </div>
            <ToastBanner />
            <ModLibrary />
          </div>

          <aside className="dashboard-side">
            <GameRootPicker />
            <ApiKeyInput />
          </aside>
        </div>
      </section>
    </main>
  );
}

export default App;