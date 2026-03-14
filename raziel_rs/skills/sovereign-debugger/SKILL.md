---
name: sovereign-debugger
description: Analyze runtime telemetry, logs, and agent state to diagnose complex system failures and performance bottlenecks. Use this when the user mentions "debugging", "latency", "errors", "crashes", or when the swarm fails to achieve consensus.
---

# Sovereign Debugger

The elite diagnostic engine for Raziel's multi-agent swarm.

## 1. Telemetry Analysis
- Monitor CPU and Memory usage via the agent's internal sysinfo metrics.
- Correlate spikes in resource usage with specific agent actions in the logstream.
- Identify "Deadlock Deserts" where agents are waiting indefinitely for neural signals.

## 2. Logstream Archaeology
- Parse the `NEURAL_LOGSTREAM` for "CRITICAL" or "ERROR" patterns.
- Trace the chain of directives that led to a failure.
- Suggest "Alchemy Research" directives to find solutions to identified errors.

## 3. Self-Healing Intervention
- When a parity violation is detected, suggest specific search-and-replace mutations to fix the regression.
- Use the `vfs` to stage patches and the `harness` to verify them.
- If the harness fails due to OS-level restrictions, suggest alternative verification strategies (e.g., temporary file shadow checks).
