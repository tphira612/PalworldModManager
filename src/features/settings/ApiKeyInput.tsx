import { useEffect, useState } from "react";
import { saveApiKey, getApiKey } from "../../utils/apiKey";

export function ApiKeyInput() {
  const [key, setKey] = useState("");
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    getApiKey().then((k) => k && setKey(k));
  }, []);

  async function handleSave() {
    await saveApiKey(key);
    setSaved(true);
  }

  return (
    <div>
      <input
        type="password"
        value={key}
        onChange={(e) => setKey(e.target.value)}
        placeholder="Nexus API Key"
      />
      <button onClick={handleSave}>Save</button>
      {saved && <span> Saved</span>}
    </div>
  );
}