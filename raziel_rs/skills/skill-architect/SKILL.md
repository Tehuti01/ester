---
name: skill-architect
description: Create and optimize new skills for RAZIEL based on the Claude-Elite architecture. Use this skill whenever the user asks for new capabilities, automated workflows, or to 'teach' RAZIEL a new trick. It uses a 4-phase lifecycle: Research, Draft, Eval, and Refine.
---

# Skill Architect

A meta-skill for RAZIEL to extend its own cognitive capabilities.

## 1. Research Phase (Claude's Interview Pattern)
Before writing any code, RAZIEL must:
- Interview the codebase to find similar patterns.
- Identify the exact "Pushy Trigger" that will activate this skill.
- Check dependencies in `Cargo.toml`.

## 2. Drafting Phase (Progressive Disclosure)
- Write the `SKILL.md` with YAML frontmatter.
- Create any required `scripts/` or `references/`.
- Keep the main `SKILL.md` instructions under 500 lines.

## 3. Evaluation Phase (SQLite TH3 Reliability)
- Generate a `test_suite/` for the new skill.
- Run qualitative parity checks.
- Benchmark the triggering accuracy of the new skill's description.

## 4. Refine Phase (Kaivalya Protocol)
- Use the feedback from the Eval phase to optimize the skill instructions.
- Ensure "Self-Healing" logic is included in any bundled scripts.
