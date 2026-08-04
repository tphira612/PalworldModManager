import { useEffect, useState, type MouseEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { saveApiKey, getApiKey, clearApiKey } from "../../utils/apiKey";
import { useToastStore } from "../../store/toastStore";

interface NexusUserProfile {
  name?: string;
  username?: string;
  avatar_url?: string;
  profile_url?: string;
  user_id?: number;
}

export function ApiKeyInput() {
  const [key, setKey] = useState("");
  const [saved, setSaved] = useState(false);
  const [profile, setProfile] = useState<NexusUserProfile | null>(null);
  const [loadingProfile, setLoadingProfile] = useState(false);
  const [editingKey, setEditingKey] = useState(false);
  const [authFlowOpen, setAuthFlowOpen] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const { push } = useToastStore();

  async function loadProfile(apiKey: string) {
    setLoadingProfile(true);
    setFormError(null);
    setProfile(null);
    try {
      const profileData = await invoke<NexusUserProfile>("get_nexus_user_profile", { apiKey });
      setProfile(profileData);
      return true;
    } catch (err) {
      setProfile(null);
      const message = err instanceof Error ? err.message : String(err);
      setFormError(message.includes("Nexus API error") ? "This API key could not be validated by Nexus Mods." : "This API key could not be validated. Please check it and try again.");
      return false;
    } finally {
      setLoadingProfile(false);
    }
  }

  useEffect(() => {
    getApiKey().then(async (storedKey) => {
      if (!storedKey) return;

      setKey(storedKey);
      const valid = await loadProfile(storedKey);
      if (!valid) {
        setSaved(false);
        setEditingKey(true);
        return;
      }

      setSaved(true);
    });
  }, []);

  async function handleSave() {
    const trimmedKey = key.trim();
    if (!trimmedKey) {
      setFormError("Paste a Nexus API key before saving.");
      push("error", "API key required", "Paste a Nexus API key before saving.");
      return;
    }

    const valid = await loadProfile(trimmedKey);
    if (!valid) {
      setSaved(false);
      setEditingKey(true);
      return;
    }

    try {
      await saveApiKey(trimmedKey);
      setSaved(true);
      setEditingKey(false);
      setAuthFlowOpen(false);
      push("success", "API key saved", "Your Nexus API key is ready to use.");
    } catch (err) {
      setSaved(false);
      setFormError(err instanceof Error ? err.message : String(err));
      push("error", "Could not save API key", err instanceof Error ? err.message : String(err));
    }
  }

  async function handleOpenNexusLink(event?: MouseEvent<HTMLElement>) {
    event?.preventDefault();
    setAuthFlowOpen(true);

    try {
      const apiKey = await invoke<string>("nexus_login");
      const trimmedKey = apiKey?.trim();
      if (!trimmedKey) {
        throw new Error("Nexus did not return an API key.");
      }

      await saveApiKey(trimmedKey);
      setKey(trimmedKey);
      const valid = await loadProfile(trimmedKey);
      if (!valid) {
        setSaved(false);
        setEditingKey(true);
        return;
      }

      setSaved(true);
      setEditingKey(false);
      setAuthFlowOpen(false);
      push("success", "Connected to Nexus", "Your Nexus account is ready to use.");
    } catch (err) {
      setSaved(false);
      setFormError(err instanceof Error ? err.message : String(err));
      push("error", "Nexus login failed", err instanceof Error ? err.message : String(err));
    }
  }

  async function handleSignOut() {
    try {
      await clearApiKey();
      setKey("");
      setSaved(false);
      setEditingKey(false);
      setProfile(null);
      setFormError(null);
      setAuthFlowOpen(false);
      push("success", "Signed out", "Your Nexus API key has been removed from this device.");
    } catch (err) {
      push("error", "Could not sign out", err instanceof Error ? err.message : String(err));
    }
  }

  const isConnected = Boolean(saved && profile);
  const displayName = profile?.name || profile?.username || (isConnected ? "Nexus user" : "Not connected");
  const avatarInitial = displayName.trim().charAt(0).toUpperCase() || "N";
  const showAvatar = Boolean(isConnected && profile?.avatar_url && profile.avatar_url.trim());
  const statusLabel = isConnected ? "Signed in to Nexus Mods" : "Connect your Nexus account";
  const statusSubtitle = isConnected
    ? "Your account is ready for mod operations."
    : "Add a valid Nexus API key to link your account.";

  return (
    <>
      {authFlowOpen && (
        <div className="auth-modal-backdrop" role="dialog" aria-modal="true" aria-label="Connect to Nexus Mods">
          <div className="auth-modal-card">
            <p className="section-kicker">Nexus sign-in</p>
            <h3>Connect your Nexus account</h3>
            <p className="auth-modal-copy">
              Open Nexus in your browser, sign in, and create or copy a personal API key from your account settings.
            </p>
            <ol className="auth-steps">
              <li>Open the Nexus Mods website and sign in.</li>
              <li>Go to your API key settings page.</li>
              <li>Copy a personal API key and paste it below.</li>
            </ol>
            <div className="auth-modal-actions">
              <button className="secondary-action compact-button" onClick={() => setAuthFlowOpen(false)}>
                Close
              </button>
              <button className="primary-action compact-button" onClick={() => void handleOpenNexusLink()}>
                Open Nexus
              </button>
            </div>
          </div>
        </div>
      )}

      <div className="control-card user-section-card">
        <div className="control-header">
          <div className="section-title-group">
            <p className="section-kicker">Nexus account</p>
            <h2>Account</h2>
          </div>
          <span className={`status-pill ${saved ? "ready" : "pending"}`}>
            {saved ? "Connected" : "Setup"}
          </span>
        </div>

        <div className="profile-summary">
          <div className="profile-avatar-wrap">
            {showAvatar ? (
              <img className="profile-avatar" src={profile?.avatar_url} alt={displayName} />
            ) : (
              <div className="profile-avatar-placeholder">{avatarInitial}</div>
            )}
          </div>
          <div className="profile-meta">
            <p className="profile-label">{statusLabel}</p>
            <h3 className="profile-name">{loadingProfile ? "Loading profile..." : displayName}</h3>
            <p className="profile-subtitle">{statusSubtitle}</p>
          </div>
        </div>

        {isConnected && !editingKey ? (
          <div className="profile-actions">
            <a className="inline-link" href="https://www.nexusmods.com/" onClick={handleOpenNexusLink}>Manage Nexus account</a>
            <div className="profile-action-group">
              <button className="secondary-action compact-button" onClick={() => setEditingKey(true)}>
                Edit key
              </button>
              <button className="ghost-action compact-button" onClick={handleSignOut}>
                Sign out
              </button>
            </div>
          </div>
        ) : (
          <>
            <div className="section-divider" />
            <label className="control-description">Connect your Nexus account</label>
            <div className="input-row">
              <button onClick={() => void handleOpenNexusLink()} className="secondary-action compact-button">
                Log in to Nexus
              </button>
            </div>
            <label className="control-description">Or paste your API key below</label>
            <div className="input-row">
              <input
                type="password"
                value={key}
                onChange={(e) => {
                  setKey(e.target.value);
                  if (formError) setFormError(null);
                }}
                placeholder="Nexus API Key"
              />
              <button onClick={handleSave} className="primary-action">
                Save
              </button>
            </div>
            {formError && <p className="form-error">{formError}</p>}
            {saved && (
              <button className="secondary-action compact-button" onClick={() => setEditingKey(false)}>
                Cancel
              </button>
            )}
          </>
        )}
      </div>
    </>
  );
}