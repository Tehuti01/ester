---
name: block-api-leaks
enabled: true
event: file
action: block
conditions:
  - field: content
    operator: regex_match
    pattern: (AI_|OPENAI_|GENAI_|AWS_|GOOGLE_)(KEY|SECRET|TOKEN)\s*[:=]\s*["']
---

🛑 **CRITICAL: POTENTIAL CREDENTIAL LEAK**

Raziel has detected a hardcoded API key or secret in your edit.
Sovereign policy prohibits committing secrets to the codebase.
Please use environment variables or `VaultSetTool` instead.
