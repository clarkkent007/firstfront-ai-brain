# Inbox - Voice Briefs & Raw Inputs

This layer captures raw, unprocessed inputs from voice dictation, quick notes, and external sources.

## Purpose

- **Capture everything**: No idea too small, no thought too messy
- **Process later**: AI or human reviews and files into proper layers
- **Audit trail**: Every input timestamped and preserved

## File Naming

```
YYYY-MM-DD_HH-MM-source-topic.md
```

Examples:
- `2026-12-11_14-30-voice-client-meeting-notes.md`
- `2026-12-11_09-15-slack-feature-idea.md`
- `2026-12-11_16-45-email-pricing-question.md`

## Processing Rules

1. **Voice briefs**: Auto-transcribed, tagged with `voice` source
2. **Slack/Email**: Forwarded via integration, tagged with source
3. **Manual**: Created directly, tagged with `manual`
4. **Weekly review**: Every Friday, process inbox → file into layers
5. **Archive**: Processed files moved to `archive/YYYY-MM/`

## Template

```markdown
# Voice Brief - 2026-12-11 14:30

**Source**: voice
**Tenant**: Acme Corp
**Timestamp**: 2026-12-11T14:30:00Z

---

[Raw transcribed content here...]

---

**Action Items** (auto-extracted or manual):
- [ ] Item 1
- [ ] Item 2

**Filed To** (after processing):
- core/ideal-client.md (updated ICP)
- sales/objections.md (added new objection)
```