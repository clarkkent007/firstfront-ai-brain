use async_trait::async_trait;
use firstfront_core::{
    GitCommit, GitFile, GitMergeResult, GitProvider, GitRepo, ProviderResult, TenantContext,
};
use std::sync::Arc;

pub struct GitSyncModule {
    git: Arc<dyn GitProvider>,
}

impl GitSyncModule {
    pub fn new(git: Arc<dyn GitProvider>) -> Self {
        Self { git }
    }

    pub async fn sync_brain(
        &self,
        _repo: &GitRepo,
        _message: &str,
        _files: Vec<GitFile>,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitCommit> {
        Ok(GitCommit {
            sha: "abc123".to_string(),
            message: "sync".to_string(),
            author: firstfront_core::GitAuthor {
                name: "FirstFront".to_string(),
                email: "brain@firstfront.local".to_string(),
                date: firstfront_core::chrono::Utc::now(),
            },
            committer: firstfront_core::GitAuthor {
                name: "FirstFront".to_string(),
                email: "brain@firstfront.local".to_string(),
                date: firstfront_core::chrono::Utc::now(),
            },
            timestamp: firstfront_core::chrono::Utc::now(),
            url: "".to_string(),
        })
    }

    pub async fn init_repo(&self, _name: &str, _tenant: &TenantContext) -> ProviderResult<GitRepo> {
        Ok(GitRepo {
            id: "0".to_string(),
            name: "repo".to_string(),
            url: "".to_string(),
            clone_url: "".to_string(),
            ssh_url: None,
            default_branch: "main".to_string(),
            is_private: true,
            owner: "owner".to_string(),
            description: None,
        })
    }
}
