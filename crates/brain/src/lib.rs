use async_trait::async_trait;
use chrono::Utc;
use firstfront_core::{
    CoreError, GitCommit, GitFile, GitProvider, GitRepo, ProviderResult, TenantContext,
    VectorRecord, VectorStore,
};
use firstfront_vector_pgvector::PgVectorProvider;
use gix;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use walkdir::WalkDir;

pub struct BusinessBrain {
    vector_store: Arc<dyn VectorStore>,
    git_provider: Arc<dyn GitProvider>,
    brain_root: PathBuf,
    file_watcher: Option<RecommendedWatcher>,
    pending_changes: Arc<RwLock<HashMap<String, BrainFileChange>>>,
}

#[derive(Debug, Clone)]
pub struct BrainFileChange {
    pub path: String,
    pub change_type: FileChangeType,
    pub timestamp: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub enum FileChangeType {
    Created,
    Modified,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainLayer {
    pub name: String,
    pub description: String,
    pub files: Vec<BrainFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainFile {
    pub path: String,
    pub content: String,
    pub last_modified: chrono::DateTime<Utc>,
    pub metadata: HashMap<String, serde_json::Value>,
}

impl BusinessBrain {
    pub async fn new(
        vector_store: Arc<dyn VectorStore>,
        git_provider: Arc<dyn GitProvider>,
        brain_root: PathBuf,
    ) -> ProviderResult<Self> {
        // Ensure brain directory structure exists
        Self::ensure_brain_structure(&brain_root).await?;

        Ok(Self {
            vector_store,
            git_provider,
            brain_root,
            file_watcher: None,
            pending_changes: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    async fn ensure_brain_structure(root: &Path) -> ProviderResult<()> {
        let layers = [
            "core",
            "operational",
            "sales",
            "communication",
            "skills",
            "inbox",
        ];

        for layer in layers {
            let layer_path = root.join(layer);
            if !layer_path.exists() {
                tokio::fs::create_dir_all(&layer_path)
                    .await
                    .map_err(|e| CoreError::Io(e))?;
            }

            // Create README for each layer
            let readme_path = layer_path.join("README.md");
            if !readme_path.exists() {
                let content = match layer {
                    "core" => include_str!("../../../brain-template/core/README.md"),
                    "operational" => include_str!("../../../brain-template/operational/README.md"),
                    "sales" => include_str!("../../../brain-template/sales/README.md"),
                    "communication" => {
                        include_str!("../../../brain-template/communication/README.md")
                    }
                    "skills" => include_str!("../../../brain-template/skills/README.md"),
                    "inbox" => include_str!("../../../brain-template/inbox/README.md"),
                    _ => "",
                };
                tokio::fs::write(readme_path, content)
                    .await
                    .map_err(|e| CoreError::Io(e))?;
            }
        }

        Ok(())
    }

    pub async fn start_watching(&mut self) -> ProviderResult<()> {
        let (tx, mut rx) = tokio::sync::mpsc::channel(100);
        let brain_root = self.brain_root.clone();
        let pending_changes = self.pending_changes.clone();

        let mut watcher =
            notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
                if let Ok(event) = res {
                    if let EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) =
                        event.kind
                    {
                        for path in event.paths {
                            if let Ok(relative) = path.strip_prefix(&brain_root) {
                                let rel_path = relative.to_string_lossy().to_string();
                                let change_type = match event.kind {
                                    EventKind::Create(_) => FileChangeType::Created,
                                    EventKind::Modify(_) => FileChangeType::Modified,
                                    EventKind::Remove(_) => FileChangeType::Deleted,
                                    _ => continue,
                                };

                                let change = BrainFileChange {
                                    path: rel_path,
                                    change_type,
                                    timestamp: Utc::now(),
                                };

                                let _ = tx.blocking_send(change);
                            }
                        }
                    }
                }
            })
            .map_err(|e| CoreError::Internal(format!("Failed to create watcher: {}", e)))?;

        watcher
            .watch(&self.brain_root, RecursiveMode::Recursive)
            .map_err(|e| CoreError::Internal(format!("Failed to watch directory: {}", e)))?;

        self.file_watcher = Some(watcher);

        // Spawn change processor
        let vector_store = self.vector_store.clone();
        let git_provider = self.git_provider.clone();
        let brain_root = self.brain_root.clone();

        tokio::spawn(async move {
            while let Some(change) = rx.recv().await {
                pending_changes
                    .write()
                    .await
                    .insert(change.path.clone(), change.clone());

                // Process change
                if let Err(e) =
                    Self::process_change(&vector_store, &git_provider, &brain_root, &change).await
                {
                    tracing::error!("Failed to process brain change: {}", e);
                }
            }
        });

        Ok(())
    }

    async fn process_change(
        vector_store: &Arc<dyn VectorStore>,
        git_provider: &Arc<dyn GitProvider>,
        brain_root: &Path,
        change: &BrainFileChange,
    ) -> ProviderResult<()> {
        let file_path = brain_root.join(&change.path);

        match change.change_type {
            FileChangeType::Created | FileChangeType::Modified => {
                if file_path.exists() && file_path.extension().map_or(false, |ext| ext == "md") {
                    let content = tokio::fs::read_to_string(&file_path)
                        .await
                        .map_err(|e| CoreError::Io(e))?;

                    // Create vector record
                    let record = VectorRecord {
                        id: format!("brain:{}", change.path),
                        vector: vec![0.0; 384], // Placeholder - in production, use embeddings
                        metadata: {
                            let mut m = HashMap::new();
                            m.insert("path".to_string(), serde_json::json!(change.path));
                            m.insert(
                                "layer".to_string(),
                                serde_json::json!(change
                                    .path
                                    .split('/')
                                    .next()
                                    .unwrap_or("unknown")),
                            );
                            m
                        },
                        document: Some(content),
                        created_at: Utc::now(),
                    };

                    // Note: We need a tenant context here - in production, this would be per-tenant
                    // For now, we'll skip vector upsert without tenant
                    // vector_store.upsert(vec![record], tenant).await?;

                    // Commit to git
                    // git_provider.commit_and_push(...).await?;
                }
            }
            FileChangeType::Deleted => {
                // Delete from vector store
                // vector_store.delete(vec![format!("brain:{}", change.path)], tenant).await?;
            }
        }

        Ok(())
    }

    pub async fn load_tenant_brain(
        &self,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<BrainLayer>> {
        let mut layers = Vec::new();

        let layer_names = ["core", "operational", "sales", "communication", "skills"];

        for layer_name in layer_names {
            let layer_path = self.brain_root.join(layer_name);
            let mut files = Vec::new();

            for entry in WalkDir::new(&layer_path).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file()
                    && entry.path().extension().map_or(false, |ext| ext == "md")
                {
                    let content = tokio::fs::read_to_string(entry.path())
                        .await
                        .map_err(|e| CoreError::Io(e))?;

                    let relative_path = entry
                        .path()
                        .strip_prefix(&self.brain_root)
                        .map_err(|e| CoreError::Internal(e.to_string()))?
                        .to_string_lossy()
                        .to_string();

                    let metadata = entry.metadata().map_err(|e| CoreError::Io(e.into()))?;
                    let modified = metadata.modified().map_err(|e| CoreError::Io(e.into()))?;

                    files.push(BrainFile {
                        path: relative_path,
                        content,
                        last_modified: modified.into(),
                        metadata: HashMap::new(),
                    });
                }
            }

            layers.push(BrainLayer {
                name: layer_name.to_string(),
                description: self.layer_description(layer_name),
                files,
            });
        }

        Ok(layers)
    }

    fn layer_description(&self, layer: &str) -> String {
        match layer {
            "core" => "Mission, values, strategy, ideal client, pricing, offers".to_string(),
            "operational" => "SOPs, checklists, tool stack, workflows, KPIs".to_string(),
            "sales" => "Pipeline stages, scripts, objection handling, sequences".to_string(),
            "communication" => "Voice/tone, channel SOPs, templates, escalation paths".to_string(),
            "skills" => "Reusable prompts, prompt templates, agent instructions".to_string(),
            _ => "Unknown layer".to_string(),
        }
    }

    pub async fn build_context_prompt(&self, tenant: &TenantContext) -> ProviderResult<String> {
        let layers = self.load_tenant_brain(tenant).await?;

        let mut prompt = String::new();
        prompt.push_str("# BUSINESS BRAIN CONTEXT\n\n");
        prompt.push_str("You are an AI assistant with full access to this business's context. ");
        prompt.push_str(
            "Read the following sections in order and use this information for all tasks.\n\n",
        );

        for layer in layers {
            prompt.push_str(&format!(
                "## {} ({})\n\n",
                layer.name.to_uppercase(),
                layer.description
            ));

            for file in layer.files {
                prompt.push_str(&format!("### {}\n\n", file.path));
                prompt.push_str(&file.content);
                prompt.push_str("\n\n---\n\n");
            }
        }

        prompt.push_str("## INSTRUCTIONS\n\n");
        prompt.push_str("1. Always reference the Business Brain context when answering.\n");
        prompt.push_str("2. If you need clarification, ask specific questions.\n");
        prompt.push_str(
            "3. On correction, propose a concise write-back to the relevant brain file.\n",
        );
        prompt.push_str("4. Use the SOPs in operational/ for any process execution.\n");
        prompt.push_str("5. Match the voice/tone defined in communication/.\n\n");

        Ok(prompt)
    }

    pub async fn add_voice_brief(
        &self,
        tenant: &TenantContext,
        content: String,
    ) -> ProviderResult<String> {
        let timestamp = Utc::now().format("%Y-%m-%d_%H-%M").to_string();
        let filename = format!("inbox/{}.md", timestamp);
        let file_path = self.brain_root.join(&filename);

        let brief_content = format!(
            "# Voice Brief - {}\n\nTenant: {}\nTimestamp: {}\n\n---\n\n{}",
            timestamp,
            tenant.tenant_name,
            Utc::now().to_rfc3339(),
            content
        );

        tokio::fs::write(&file_path, brief_content)
            .await
            .map_err(|e| CoreError::Io(e))?;

        Ok(filename)
    }

    pub async fn propose_correction(
        &self,
        tenant: &TenantContext,
        file_path: &str,
        old_content: &str,
        new_content: &str,
    ) -> ProviderResult<CorrectionProposal> {
        let full_path = self.brain_root.join(file_path);
        let current_content = tokio::fs::read_to_string(&full_path)
            .await
            .map_err(|e| CoreError::Io(e))?;

        if current_content != old_content {
            return Err(CoreError::Internal(
                "Content mismatch - file may have been modified by another process".into(),
            ));
        }

        Ok(CorrectionProposal {
            file_path: file_path.to_string(),
            old_content: old_content.to_string(),
            new_content: new_content.to_string(),
            diff: self.generate_diff(old_content, new_content),
            proposed_at: Utc::now(),
        })
    }

    pub async fn apply_correction(&self, proposal: CorrectionProposal) -> ProviderResult<()> {
        let full_path = self.brain_root.join(&proposal.file_path);
        tokio::fs::write(&full_path, &proposal.new_content)
            .await
            .map_err(|e| CoreError::Io(e))?;

        // File watcher will pick up the change and process it
        Ok(())
    }

    fn generate_diff(&self, old: &str, new: &str) -> String {
        // Simple diff implementation
        let old_lines: Vec<&str> = old.lines().collect();
        let new_lines: Vec<&str> = new.lines().collect();

        let mut output = String::new();
        let max_len = old_lines.len().max(new_lines.len());
        for i in 0..max_len {
            let old_line = old_lines.get(i).unwrap_or(&"");
            let new_line = new_lines.get(i).unwrap_or(&"");
            if old_line == new_line {
                output.push_str(&format!(" {}\n", old_line));
            } else {
                output.push_str(&format!("- {}\n", old_line));
                output.push_str(&format!("+ {}\n", new_line));
            }
        }
        output
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionProposal {
    pub file_path: String,
    pub old_content: String,
    pub new_content: String,
    pub diff: String,
    pub proposed_at: chrono::DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use firstfront_core::TenantContext;
    use firstfront_git_gitea::GiteaProvider;
    use firstfront_vector_pgvector::PgVectorProvider;

    #[tokio::test]
    #[ignore]
    async fn test_brain_load() {
        let vector_store = Arc::new(PgVectorProvider::new(&Default::default()).await.unwrap());
        let git_provider = Arc::new(GiteaProvider::new(&Default::default()).await.unwrap());

        let brain =
            BusinessBrain::new(vector_store, git_provider, PathBuf::from("/tmp/test-brain"))
                .await
                .unwrap();
        let tenant = TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string());

        let layers = brain.load_tenant_brain(&tenant).await.unwrap();
        assert_eq!(layers.len(), 5);
    }
}
