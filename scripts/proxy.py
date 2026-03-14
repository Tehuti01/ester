import os
import itertools
import requests
import json
from typing import List, Dict, Any

class SovereignVault:
    """Handles round-robin rotation of frontier API keys."""
    def __init__(self):
        # Initialize key cycles from environment variables
        self.nvidia_keys = itertools.cycle([
            os.environ.get(f"NVIDIA_API_KEY_{i}", "") for i in range(1, 7)
        ])
        self.nebius_keys = itertools.cycle([
            os.environ.get(f"NEBIUS_API_KEY_{i}", "") for i in range(1, 4)
        ])
        self.gemini_key = os.environ.get("GEMINI_API_KEY", "")

    def get_nvidia_key(self) -> str:
        key = next(self.nvidia_keys)
        if not key: raise ValueError("NVIDIA_API_KEY_X not found in environment.")
        return key

    def get_nebius_key(self) -> str:
        key = next(self.nebius_keys)
        if not key: raise ValueError("NEBIUS_API_KEY_X not found in environment.")
        return key

class RazielProxy:
    """Routes payloads across the multi-provider network."""
    def __init__(self):
        self.vault = SovereignVault()
        self.nvidia_url = "https://integrate.api.nvidia.com/v1/chat/completions"
        self.nebius_url = "https://api.tokenfactory.nebius.com/v1/chat/completions"

    def chat(self, provider: str, payload: Dict[str, Any]) -> Dict[str, Any]:
        if provider == "nvidia":
            url = self.nvidia_url
            key = self.vault.get_nvidia_key()
        elif provider == "nebius":
            url = self.nebius_url
            key = self.vault.get_nebius_key()
        else:
            raise ValueError(f"Unknown provider: {provider}")

        headers = {
            "Authorization": f"Bearer {key}",
            "Content-Type": "application/json"
        }

        response = requests.post(url, headers=headers, json=payload)
        if response.status_code == 429:
            # Recursively attempt next key in rotation
            print(f"[VAULT] Rate limit reached for {provider}. Rotating key...")
            return self.chat(provider, payload)
        
        return response.json()

if __name__ == "__main__":
    # Test scaffolding
    print("Raziel API Proxy Initialized. Parity: 100%.")
