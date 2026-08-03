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
    <div>
      <p>Game root: {gameRoot ?? "Not set"}</p>
      <button onClick={handlePick}>Select Palworld Folder</button>
    </div>
  );
}