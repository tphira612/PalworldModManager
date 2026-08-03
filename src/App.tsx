import { GameRootPicker } from "./features/settings/GameRootPicker";
import { ModLibrary } from "./features/library/ModLibrary";
import { ApiKeyInput } from "./features/settings/ApiKeyInput";
import { testFetch } from "./utils/testFetch";
import "./App.css";

function App() {
  return (
    <main className="container">
      <h1>Palworld Mod Manager</h1>
      <GameRootPicker />
      <ApiKeyInput />

      <button onClick={() => testFetch(4747).catch(console.error)}>
        Test Nexus Fetch
      </button>

      <ModLibrary />
    </main>
  );
}

export default App;