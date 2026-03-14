---
name: force-validation
enabled: true
event: stop
action: block
conditions:
  - field: transcript
    operator: not_contains
    pattern: cargo (test|check)
---

⚠️ **SOVEREIGN VALIDATION MISSING**

No `cargo check` or `cargo test` detected in the session history. 
Raziel cannot guarantee code integrity without validation.
Please run tests before concluding the directive.
