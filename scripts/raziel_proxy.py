import os
import itertools
import uvicorn
from fastapi import FastAPI, Request, HTTPException
from fastapi.responses import JSONResponse, StreamingResponse
from pydantic import BaseModel
from typing import List, Optional, Dict, Any, Union
import httpx
import json
from dotenv import load_dotenv

load_dotenv()

app = FastAPI()

class Message(BaseModel):
    role: str
    content: Union[str, List[Dict[str, Any]]]

class ChatCompletionRequest(BaseModel):
    model: str
    messages: List[Message]
    temperature: Optional[float] = 1.0
    top_p: Optional[float] = 1.0
    max_tokens: Optional[int] = None
    stream: Optional[bool] = False
    tools: Optional[List[Dict[str, Any]]] = None
    tool_choice: Optional[Union[str, Dict[str, Any]]] = None

class SovereignVault:
    def __init__(self):
        self.nvidia_keys = itertools.cycle([
            os.getenv(f"NVIDIA_API_KEY_{i}") for i in range(1, 7) if os.getenv(f"NVIDIA_API_KEY_{i}")
        ])
        self.nebius_keys = itertools.cycle([
            os.getenv(f"NEBIUS_API_KEY_{i}") for i in range(1, 4) if os.getenv(f"NEBIUS_API_KEY_{i}")
        ])

    def get_nvidia_key(self) -> str:
        try:
            return next(self.nvidia_keys)
        except StopIteration:
            raise HTTPException(status_code=500, detail="No NVIDIA keys configured")

    def get_nebius_key(self) -> str:
        try:
            return next(self.nebius_keys)
        except StopIteration:
            raise HTTPException(status_code=500, detail="No Nebius keys configured")

vault = SovereignVault()

NVIDIA_URL = "https://integrate.api.nvidia.com/v1/chat/completions"
NEBIUS_URL = "https://api.tokenfactory.nebius.com/v1/chat/completions"

PROVIDER_MAP = {
    "minimaxai/minimax-m2.5": "nvidia",
    "z-ai/glm5": "nvidia",
    "deepseek-ai/deepseek-v3.2": "nvidia",
    "qwen/qwen3.5-397b-a17b": "nvidia",
    "google/gemma-3-27b-it-fast": "nebius",
}

async def forward_request(request: ChatCompletionRequest):
    provider = PROVIDER_MAP.get(request.model)
    if not provider:
        # Default to NVIDIA if unknown, or handle appropriately
        provider = "nvidia" 

    if provider == "nvidia":
        url = NVIDIA_URL
        key = vault.get_nvidia_key()
    else:
        url = NEBIUS_URL
        key = vault.get_nebius_key()

    headers = {
        "Authorization": f"Bearer {key}",
        "Content-Type": "application/json",
        "Accept": "text/event-stream" if request.stream else "application/json"
    }

    # Prepare payload (filtering out None values to avoid API errors)
    payload = request.model_dump(exclude_none=True)
    
    # Specific adjustments for models
    if "deepseek" in request.model or "glm5" in request.model:
        # Add thinking/reasoning parameters if needed, though usually handled by model default
        pass

    async with httpx.AsyncClient(timeout=120.0) as client:
        try:
            if request.stream:
                async def stream_generator():
                    async with client.stream("POST", url, json=payload, headers=headers) as response:
                        if response.status_code != 200:
                            yield json.dumps({"error": f"Provider returned {response.status_code}"}).encode()
                            return
                        async for line in response.aiter_lines():
                            if line:
                                yield f"{line}\n".encode()

                return StreamingResponse(stream_generator(), media_type="text/event-stream")
            else:
                response = await client.post(url, json=payload, headers=headers)
                if response.status_code == 429:
                    # Simple retry logic could go here, for now just fail
                    raise HTTPException(status_code=429, detail="Provider Rate Limit")
                return JSONResponse(content=response.json(), status_code=response.status_code)

        except httpx.RequestError as exc:
             raise HTTPException(status_code=500, detail=f"Request failed: {exc}")

@app.post("/v1/chat/completions")
async def chat_completions(request: ChatCompletionRequest):
    return await forward_request(request)

if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8000)
