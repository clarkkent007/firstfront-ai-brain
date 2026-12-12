#![allow(unused_imports, dead_code)]
use async_trait::async_trait;
use firstfront_core::{
    CoreError, GitAuthor, GitCommit, GitFile, GitMergeResult, GitProvider, GitRepo, ProviderResult,
    TenantContext,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub struct GiteaProvider {
    config: firstfront_core::config::GiteaConfig,
}

impl GiteaProvider {
    pub async fn new(config: &firstfront_core::config::GiteaConfig) -> ProviderResult<Self> {
        Ok(Self {
            config: config.clone(),
        })
    }
}

#[async_trait]
impl GitProvider for GiteaProvider {
    async fn init_repo(
        &self,
        _repo_name: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitRepo> {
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

    async fn clone_repo(
        &self,
        _repo_url: &str,
        _local_path: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitRepo> {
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

    async fn commit_and_push(
        &self,
        _repo: &GitRepo,
        _message: &str,
        _files: Vec<GitFile>,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitCommit> {
        Ok(GitCommit {
            sha: "abc123".to_string(),
            message: "commit".to_string(),
            author: GitAuthor {
                name: "FirstFront".to_string(),
                email: "brain@firstfront.local".to_string(),
                date: firstfront_core::chrono::Utc::now(),
            },
            committer: GitAuthor {
                name: "FirstFront".to_string(),
                email: "brain@firstfront.local".to_string(),
                date: firstfront_core::chrono::Utc::now(),
            },
            timestamp: firstfront_core::chrono::Utc::now(),
            url: "".to_string(),
        })
    }

    async fn pull(&self, _repo: &GitRepo, _tenant: &TenantContext) -> ProviderResult<()> {
        Ok(())
    }

    async fn get_file(
        &self,
        _repo: &GitRepo,
        _path: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<Option<GitFile>> {
        Ok(None)
    }

    async fn list_files(
        &self,
        _repo: &GitRepo,
        _path: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<Vec<GitFile>> {
        Ok(vec![])
    }

    async fn create_branch(
        &self,
        _repo: &GitRepo,
        _branch_name: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<()> {
        Ok(())
    }

    async fn merge_branch(
        &self,
        _repo: &GitRepo,
        _from_branch: &str,
        _to_branch: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitMergeResult> {
        Ok(GitMergeResult {
            merged: true,
            commit_sha: Some("abc123".to_string()),
            conflicts: vec![],
        })
    }

    fn provider_name(&self) -> &'static str {
        "gitea"
    }
}
