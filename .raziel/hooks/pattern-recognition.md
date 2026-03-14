---
name: pattern-recognition
enabled: true
event: prompt
action: warn
conditions:
  - field: user_prompt
    operator: contains
    pattern: "how do I"
---

💡 **TIP: ARCHITECTURAL ALIGNMENT**

When asking "how to", remember that Raziel prefers a **Sovereign VFS-first** approach. 
Consider asking: "Architect, what is the best blueprint for this change?" 
This will engage the `SwarmRouter` for an elite design phase.
