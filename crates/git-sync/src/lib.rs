use firstfront_core::{
    CoreError, GitCommit, GitFile, GitProvider, GitRepo, ProviderResult, TenantContext,
};
use firstfront_git_gitea::GiteaProvider;
use firstfront_git_github::GitHubProvider;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::Arc;

pub struct GitSyncModule {
    gitea: Arc<GiteaProvider>,
    github: Arc<GitHubProvider>,
    watcher: Option<RecommendedWatcher>,
}

impl GitSyncModule {
    pub fn new(gitea: Arc<GiteaProvider>, github: Arc<GitHubProvider>) -> Self {
        Self {
            gitea,
            github,
            watcher: None,
        }
    }

    pub async fn sync_brain(
        &self,
        repo: &GitRepo,
        message: &str,
        files: Vec<GitFile>,
        tenant: &TenantContext,
    ) -> ProviderResult<GitCommit> {
        // Try Gitea first, fallback to GitHub
        self.gitea
            .commit_and_push(repo, message, files.clone(), tenant)
            .await
            .or_else(|_| self.github.commit_and_push(repo, message, files, tenant))
    }

    pub async fn init_repo(&self, name: &str, tenant: &TenantContext) -> ProviderResult<GitRepo> {
        self.gitea
            .init_repo(name, tenant)
            .await
            .or_else(|_| self.github.init_repo(name, tenant))
    }
}
