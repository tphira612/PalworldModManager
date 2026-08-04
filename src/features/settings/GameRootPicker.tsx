import { useAppState } from "../../state";
import { selectGameRoot } from "../../utils/paths";

export function GameRootPicker() {
  const { gameRoot, setGameRoot } = useAppState();

  async function handlePick() {
    try {
      const path = await selectGameRoot();
      if (path) setGameRoot(path);
    } catch (err) {
      alert((err as Error).message);
    }
  }

  return (
    <div className="control-card">
      <div className="control-header">
        <h2>Game folder</h2>
        <span className={`status-pill ${gameRoot ? "ready" : "pending"}`}>
          {gameRoot ? "Ready" : "Not set"}
        </span>
      </div>
      <p className="control-description">Choose your Palworld installation folder to enable mod management.</p>
      <button onClick={handlePick} className="primary-action">
        Select Palworld Folder
      </button>
      <p className="control-value">{gameRoot ?? "No folder selected yet"}</p>
    </div>
  );
}