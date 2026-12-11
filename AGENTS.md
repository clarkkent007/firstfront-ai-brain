# AGENTS.md - FirstFront AI Brain Integration

## Overview

This project uses **FirstFront AI Brain** — a local, version-controlled business context system. Every AI agent working in this repository MUST read the Business Brain before executing any task.

## Business Brain Location

```
brain/
├── core/              # Mission, values, strategy, ICP, offers, pricing
├── operational/       # SOPs, tool stack, workflows, KPIs, checklists
├── sales/             # Pipeline, scripts, objections, sequences
├── communication/     # Voice/tone, channel SOPs, templates
├── skills/            # Prompt templates, agent configs, evals
└── inbox/             # Voice briefs, raw inputs (process weekly)
```

## Mandatory Pre-Task Protocol

**BEFORE EVERY TASK**, read the Business Brain in this exact order:

1. **core/** — Understand the business: mission, values, ICP, what we sell, pricing
2. **operational/** — Know the SOPs, tool stack, workflows, KPIs
3. **sales/** — Know the pipeline, scripts, objection handling
4. **communication/** — Match voice/tone, follow channel SOPs
5. **skills/** — Use approved prompt templates and agent configs

## Reading Instructions

```bash
# Read all brain files (run this before every task)
cat brain/core/*.md
cat brain/operational/*.md
cat brain/operational/sops/*.md
cat brain/sales/*.md
cat brain/communication/*.md
cat brain/communication/channel-sops/*.md
cat brain/skills/*.md
cat brain/skills/prompts/*.md
```

## Context Injection for API Calls

When using the FirstFront API, the Business Brain context is automatically injected:

```bash
# Chat with full business context
curl -X POST http://localhost:3000/api/v1/chat \
  -H "X-Tenant-ID: <tenant-id>" \
  -H "Authorization: Bearer <token>" \
  -d '{"message": "Your task here"}'
```

The API reads the tenant's brain/ folder and prepends it to your prompt automatically.

## Voice Input

Voice briefs are captured via hotkey (Super+V) and saved to `brain/inbox/`:

```bash
# Transcribe audio file
curl -X POST http://localhost:3000/api/v1/voice/file \
  -H "X-Tenant-ID: <tenant-id>" \
  -H "Authorization: Bearer <token>" \
  -d '{"file_path": "/path/to/audio.wav"}'
```

Process inbox items during weekly review — file into appropriate brain layer.

## Correction Capture Loop

**CRITICAL**: When the user corrects you, you MUST propose a write-back to the relevant brain file.

### Process:
1. User corrects: "Actually, our ICP is Series B companies, not Series A"
2. You identify the file: `brain/core/ideal-client.md`
3. You propose a concise diff:
   ```markdown
   ## Correction Proposal
   **File**: brain/core/ideal-client.md
   **Change**: Update ICP from "Series A" to "Series B"
   **Diff**:
   - Series A companies ($1M-$10M ARR)
   + Series B companies ($10M-$50M ARR)
   ```
4. User approves → You write the change to the file
5. File watcher picks up change → Updates vector index + Git commit

### Implementation:
```rust
// Propose correction
let proposal = brain.propose_correction(
    &tenant_context,
    "core/ideal-client.md",
    "Series A companies ($1M-$10M ARR)",
    "Series B companies ($10M-$50M ARR)"
).await?;

// Apply after user approval
brain.apply_correction(proposal).await?;
```

## Task Execution Rules

### DO
- ✅ Read brain/ before every task
- ✅ Follow SOPs in operational/sops/ for any process
- ✅ Match voice/tone from communication/voice-tone.md
- ✅ Use prompt templates from skills/prompts/
- ✅ Propose corrections on user feedback
- ✅ Ask clarifying questions when brain context is insufficient

### DON'T
- ❌ Assume business context not in brain/
- ❌ Invent SOPs — check operational/sops/ first
- ❌ Use generic templates — use skills/prompts/
- ❌ Ignore corrections — always propose write-back
- ❌ Commit directly to brain/ — propose, user approves, then write

## Channel-Specific SOPs

Before communicating on any channel, read the corresponding SOP:

| Channel | SOP File |
|---------|----------|
| Email | `brain/communication/channel-sops/email.md` |
| LinkedIn | `brain/communication/channel-sops/linkedin.md` |
| Slack | `brain/communication/channel-sops/slack.md` |
| Phone | `brain/communication/channel-sops/phone.md` |
| Demo | `brain/communication/channel-sops/demo.md` |

## Prompt Templates

Use approved templates from `brain/skills/prompts/` for common tasks:

| Task | Template |
|------|----------|
| Cold email | `skills/prompts/cold-email.md` |
| Discovery call | `skills/prompts/discovery-call.md` |
| Proposal | `skills/prompts/proposal.md` |
| Objection handling | `skills/prompts/objection-handling.md` |
| Demo script | `skills/prompts/demo-script.md` |
| Follow-up | `skills/prompts/follow-up.md` |

## Weekly Review Protocol

Every Friday:
1. Process `brain/inbox/` — file each item into correct layer
2. Archive processed items to `brain/inbox/archive/YYYY-MM/`
3. Review and update stale brain files
4. Commit changes with message: `chore(brain): weekly review YYYY-MM-DD`

## Git Integration

The brain/ folder is a Git repository (or worktree). All changes:
- Are committed automatically on write-back
- Include author: "FirstFront AI Brain <brain@firstfront.local>"
- Message format: `type(brain): description`

## Environment Variables

```bash
# Required for API access
export FF_TENANT_ID="your-tenant-id"
export FF_API_TOKEN="your-api-token"
export FF_API_URL="http://localhost:3000"

# Optional
export FF_BRAIN_PATH="/path/to/brain"  # Default: ./brain
export FF_LOG_LEVEL="info"
```

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Brain context not found" | Run `ff brain context` to verify brain loads |
| "Provider not configured" | Check tenant config has all required providers |
| "Voice not working" | Verify faster-whisper service running on port 8080 |
| "Correction failed" | Ensure file exists and old_content matches exactly |

## Quick Reference Commands

```bash
# Initialize brain in new project
ff init my-project

# Start full stack
docker compose up -d

# Run migrations
ff migrate run

# Create tenant
ff tenant create --config config/tenant.toml

# Start API server
ff serve

# Test all providers
ff test all

# Voice capture (hotkey: Super+V)
ff voice start

# Transcribe file
ff voice transcribe audio.wav

# Load brain context
ff brain context

# Propose correction
ff brain correct core/ideal-client.md "old text" "new text"
```

---

**Remember**: The Business Brain is the single source of truth for this business. If it's not in brain/, it doesn't exist for AI purposes. Keep it current, keep it accurate, and always propose corrections on feedback.