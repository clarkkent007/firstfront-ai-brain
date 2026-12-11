# Approved Tool Stack

## Core Infrastructure
| Category | Tool | Purpose | Config Location |
|----------|------|---------|-----------------|
| Language | Rust 1.78+ | Primary backend | `rust-toolchain.toml` |
| Runtime | Tokio | Async runtime | `Cargo.toml` |
| Web Framework | Axum | HTTP server | `crates/api` |
| Database | PostgreSQL + pgvector | Primary DB + vectors | `docker-compose.yml` |
| Cache | Redis | Sessions, rate limiting | `docker-compose.yml` |
| Message Queue | Redis Streams / NATS | Async processing | `docker-compose.yml` |
| Object Storage | MinIO | File storage | `docker-compose.yml` |
| Git Server | Gitea | Self-hosted Git | `docker-compose.yml` |
| Automation | Windmill | Workflow engine | `docker-compose.yml` |
| Monitoring | VictoriaMetrics + Grafana | Metrics & dashboards | `docker-compose.yml` |
| Logging | Loki + Promtail | Log aggregation | `docker-compose.yml` |
| Tracing | Jaeger | Distributed tracing | `docker-compose.yml` |

## AI/ML Stack
| Category | Tool | Purpose | Config Location |
|----------|------|---------|-----------------|
| Local LLM | Ollama | Model serving | `docker-compose.yml` |
| Embeddings | Ollama (nomic-embed-text) | Vector embeddings | `crates/brain` |
| Voice STT | faster-whisper | Speech-to-text | `docker-compose.yml` |
| Voice TTS | Piper / Coqui | Text-to-speech | `docker-compose.yml` |

## Communication
| Category | Tool | Purpose | Config Location |
|----------|------|---------|-----------------|
| Email | Postal (self-hosted) | Transactional email | `docker-compose.yml` |
| SMS | Gammu + Android gateway | SMS via SIM | `docker-compose.yml` |
| Chat | Matrix/Element | Team chat | External |

## Development
| Category | Tool | Purpose |
|----------|------|---------|
| Editor | VS Code + rust-analyzer | Primary IDE |
| Git | Git + Gitea | Version control |
| CI/CD | GitHub Actions | Automation |
| Container | Docker + Docker Compose | Containerization |
| Deploy | Kamal / Docker Swarm | Deployment |

## Forbidden / Requires Approval
- ❌ Electron/Tauri for new desktop apps (use Web)
- ❌ Python for new services (use Rust)
- ❌ MongoDB (use PostgreSQL)
- ❌ GraphQL (use tRPC/REST)
- ❌ Kubernetes (use Docker Swarm/Kamal until >10 services)
- ❌ New SaaS dependencies without security review

## Adding New Tools
1. Create ADR (Architecture Decision Record) in `docs/adr/`
2. Security review (license, vulnerabilities, data handling)
3. Cost analysis (infrastructure, licensing, maintenance)
4. Team approval (2+ engineers)
5. Document in this file
6. Add to `docker-compose.yml` if infrastructure