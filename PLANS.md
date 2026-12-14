# Execution plans

For a cross-crate change, boot/installer/storage/network mutation, security boundary, update or significant refactor, create a self-contained plan in docs/plans/<task-id>.md. Small changes may use a short checklist in the task description. Plans must work without chat history.

Required sections:
1. Goal and non-goals; requirement IDs and relevant ADRs.
2. Current facts: branch, base SHA, files, reproducible observed behavior.
3. Design: interfaces, state transitions, privilege boundary, dependencies; alternatives and reason.
4. Milestones: small independently testable changes with commands, expected outputs and acceptance conditions.
5. Safety: destructive targets limited to virtual fixtures; failure injection, rollback, secrets and data preservation.
6. Progress: dated checklist, actual tests and failures, surprises, decisions, blockers.
7. Handoff: changed paths, commit or uncommitted state, exact next action, known limitations, how to reproduce.

Do not mark milestones done without evidence. Keep plans updated as reality changes. If a specification is incomplete, document assumptions and use a reversible implementation; changes to owner requirements need owner approval. Never use a plan to silently broaden permissions.
