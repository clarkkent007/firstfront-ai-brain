# FirstFront AI Brain

> **Your business context, version-controlled. Every AI agent reads it before acting.**

FirstFront AI Brain is a **local-first, provider-agnostic** platform that gives AI agents persistent, structured context about your business. Instead of pasting the same background into every prompt, you maintain a living `brain/` folder that agents read automatically.

## Why FirstFront?

| Problem | FirstFront Solution |
|---------|---------------------|
| AI forgets your business between sessions | Persistent context in `brain/` folder |
| Re-explaining ICP, SOPs, scripts every time | Agents read `brain/` before every task |
| Vendor lock-in to OpenAI/Anthropic | Swap providers via config (Ollama, OpenAI, Anthropic, vLLM) |
| No voice input for AI | Built-in faster-whisper hotkey capture |
| AI hallucinates your processes | Correction capture loop writes back to `brain/` |
| Cloud-only, expensive, private data leaves your infra | Self-hosted, free tier, your data stays local |

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                      FIRSTFRONT AI BRAIN                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐         │
│  │   TENANT    │    │  PROVIDER   │    │   CORE      │         │
│  │  CONFIGS    │───▶│  REGISTRY   │───▶│  TRAITS     │         │
│  │  (TOML)     │    │  (DI)       │    │  (RUST)     │         │
│  └─────────────┘    └─────────────┘    └─────────────┘         │
│         │                   │                   │               │
│         ▼                   ▼                   ▼               │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │                    PROVIDER ADAPTERS                     │   │
│  │  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐  │   │
│  │  │ LLM    │ │ Vector │ │ Voice  │ │ Email  │ │ SMS    │  │   │
│  │  │ Ollama │ │ pgvect │ │Whisper │ │ Postal │ │ Gammu  │  │   │
│  │  │ OpenAI │ │ Pinec. │ │OpenAI  │ │ Resend │ │ Twilio │  │   │
│  │  └────────┘ └────────┘ └────────┘ └────────┘ └────────┘  │   │
│  └─────────────────────────────────────────────────────────┘   │
│         │                   │                   │               │
│         ▼                   ▼                   ▼               │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │                    APPLICATION LAYER                     │   │
│  │  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐  │   │
│  │  │ Brain  │ │ Voice  │ │ CRM    │ │ Comms  │ │ Auto   │  │   │
│  │  │        │ │        │ │        │ │        │ │        │  │   │
│  │  └────────┘ └────────┘ └────────┘ └────────┘ └────────┘  │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

## Business Brain Structure

```
brain/
├── core/              # Mission, values, strategy, ICP, offers, pricing
├── operational/       # SOPs, tool stack, workflows, KPIs, checklists
├── sales/             # Pipeline, scripts, objections, sequences
├── communication/     # Voice/tone, channel SOPs, templates
├── skills/            # Prompt templates, agent configs, evals
└── inbox/             # Voice briefs, raw inputs (processed weekly)
```

## Quick Start

### 1. Prerequisites
- Rust 1.78+
- Docker & Docker Compose
- (Optional) NVIDIA GPU for local LLM/voice

### 2. Initialize Project
```bash
cargo install --git https://github.com/firstfront/ai-brain ff
ff init my-project
cd my-project
```

### 3. Configure
```bash
# Edit tenant config
cp config/tenant.toml.example config/tenant.toml
# Fill in your values

# Start infrastructure
docker compose up -d
```

### 4. Set Up Database
```bash
ff migrate run
ff tenant create --config config/tenant.toml
```

### 5. Start Server
```bash
ff serve
# API at http://localhost:3000
```

### 6. Use with Any Agent
Add `AGENTS.md` to your project root:
```markdown
# AGENTS.md

Before every task, read the Business Brain context:
1. Read `brain/core/*.md` - mission, values, ICP, offers
2. Read `brain/operational/*.md` - SOPs, tool stack, workflows
3. Read `brain/sales/*.md` - pipeline, scripts, objections
4. Read `brain/communication/*.md` - voice/tone, channel SOPs
5. Read `brain/skills/*.md` - prompt templates, agent configs

On user correction, propose a concise write-back to the relevant brain file.
Treat `brain/inbox/*.md` as new briefs to process.
```

## Provider Options

Every capability has **free/self-hosted** and **paid/cloud** options:

| Capability | Free (Self-Hosted) | Paid (Cloud) |
|------------|-------------------|--------------|
| **LLM** | Ollama, llama.cpp, vLLM | OpenAI, Anthropic, Cohere |
| **Vector DB** | pgvector (PostgreSQL) | Pinecone, Weaviate, Qdrant |
| **Voice STT** | faster-whisper | OpenAI Whisper, Deepgram |
| **Email** | Postal, Listmonk | Resend, SendGrid, SES |
| **SMS** | Gammu (Android gateway) | Twilio, Plivo, Telnyx |
| **Automation** | Windmill, n8n, Temporal | Zapier, Make, n8n Cloud |
| **Storage** | MinIO, Garage, SeaweedFS | S3, R2, GCS |
| **Auth** | Authentik, Keycloak | Clerk, Auth0, Supabase |
| **Git** | Gitea, Forgejo | GitHub, GitLab |
| **Calendar** | Radicale (CalDAV) | Cal.com, Nylas, Google |

**Switch via config** — no code changes needed.

## API Endpoints

```bash
# Chat with Business Brain context
curl -X POST http://localhost:3000/api/v1/chat \
  -H "X-Tenant-ID: my-company" \
  -H "Authorization: Bearer <token>" \
  -d '{"message": "Write a cold email for my ICP"}'

# Voice capture
curl -X POST http://localhost:3000/api/v1/voice/toggle \
  -H "X-Tenant-ID: my-company" \
  -H "Authorization: Bearer <token>" \
  -d '{"action": "start"}'

# Get brain context
curl http://localhost:3000/api/v1/brain/context \
  -H "X-Tenant-ID: my-company" \
  -H "Authorization: Bearer <token>"
```

## Development

### Project Structure
```
firstfront-ai-brain/
├── crates/
│   ├── core/                 # Traits, config, registry, tenant mgmt
│   ├── providers/            # Provider adapters (30+ crates)
│   ├── brain/                # Business Brain logic
│   ├── voice/                # Voice capture & processing
│   ├── api/                  # HTTP API server
│   ├── cli/                  # CLI binary (ff)
│   └── ...                   # CRM, comms, automation, billing, etc.
├── brain-template/           # Default brain folder structure
├── docker-compose.yml        # Full local stack
├── Cargo.toml               # Workspace root
└── .github/workflows/       # CI/CD
```

### Adding a New Provider
1. Create crate in `crates/providers/<name>/`
2. Implement the relevant trait from `firstfront-core`
3. Add to `ProviderRegistry::from_config()`
4. Add config variant in `crates/core/src/config.rs`
4. Register in `Cargo.toml` workspace members

## License

MIT OR Apache-2.0

## Contributing

1. Fork the repo
2. Create feature branch
3. Run `cargo fmt && cargo clippy && cargo test`
4. Submit PR

## Community

- Discord: [FirstFront Community](https://discord.gg/firstfront)
- Twitter: [@FirstFrontAI](https://twitter.com/FirstFrontAI)
- GitHub: [github.com/firstfront/ai-brain](https://github.com/firstfront/ai-brain)