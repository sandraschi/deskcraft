---
created: 2026-12-03T23:47:00+01:00
agent: agy
model: gemini-4
status: done
tags: [deskcraft, rust, handover, craft-biz, portfolio-audit]
pinned_head: 576c956
pinned_dirty: 0
---

## What's happening right now
DeskCraft is at v0.2.0 (published on GitHub Releases 2026-11-13) with a 4-crate pure-Rust workspace (`deskcraft-store`, `deskcraft-core`, `deskcraft-mcp`, `deskcraft-app`), 14 MCP tools, MIME `.eml`/maildir ingest with RFC 5322 threading, Austrian business-hours SLA tracking, macro reply drafts, egui desktop workstation, cross-app bus escalation/signals, and Windows packaging (NSIS setup, portable zip, plain binaries, `.mcpb`, SHA256SUMS). docs/PRD.md header and release status have been synced to v0.2.0.

## Last concrete action
- Audited `Cargo.toml` (v0.2.0), `docs/TOOLS.md` (14 tools), `README.md`, `docs/PRD.md`, and GitHub release `v0.2.0`.
- Updated `docs/PRD.md` in commit `576c956` (corrected stale `Today (v0.1.0)` header to `v0.2.0`, updated `signal.negative` -> gaincraft status, noted shipped `v0.2.0` release assets).

## Next step
Store email attachments on ingest and render them in the ticket conversation view, or make SLA targets and business hours configurable with pause-on-pending.

## Blockers
None.

## Open items from earlier handovers
None (first dated handover in this repository).

## Context the next agent needs
- **Replaces:** Zendesk / Freshdesk / shared support mailboxes for a 1-10 person team.
- **Deliberate boundaries (not missing features):** Never sends SMTP email (drafts `.eml` files for the user's mail client); no direct IMAP login (defer to `lookcraft` local store so the fleet has one mail stack); no AI sentiment (documented keyword heuristic only); email-only (no customer portal, chat, or phone); local SQLite with zero cloud/telemetry.
- **Known honest gaps:** Unsent composer text is not persisted across restarts; pending status does not pause the SLA clock; attachments are not stored; ASCII-only case-insensitive subject fallback; no Outlook `.msg` support; no ticket merge/split; synthetic demo mail only.
- **Cross-app bus:** Emits `ticket.escalated` to `taskcraft` and `signal.negative` to `gaincraft` (both verified end-to-end).
