use crate::config::GiteaConfig;
use async_trait::async_trait;
use firstfront_core::{
    CoreError, GitAuthor, GitCommit, GitFile, GitMergeResult, GitProvider, GitRepo, ProviderResult,
    TenantContext,
};
use gix::Repository;
use reqwest::Client;
use std::path::Path;
use std::sync::Arc;

pub struct GiteaProvider {
    config: GiteaConfig,
    client: Client,
}

impl GiteaProvider {
    pub async fn new(config: &GiteaConfig) -> ProviderResult<Self> {
        let client = Client::new();

        // Test connection
        let url = format!("{}/api/v1/user", config.base_url.trim_end_matches('/'));
        let response = client
            .get(&url)
            .bearer_auth(&config.token)
            .send()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to connect to Gitea: {}", e)))?;

        if !response.status().is_success() {
            return Err(CoreError::Git("Gitea authentication failed".into()));
        }

        Ok(Self {
            config: config.clone(),
            client,
        })
    }

    fn api_url(&self, path: &str) -> String {
        format!(
            "{}/api/v1{}",
            self.config.base_url.trim_end_matches('/'),
            path
        )
    }
}

#[async_trait]
impl GitProvider for GiteaProvider {
    async fn init_repo(&self, repo_name: &str, _tenant: &TenantContext) -> ProviderResult<GitRepo> {
        let owner = self
            .config
            .organization
            .as_deref()
            .unwrap_or(&self.config.username);
        let url = self.api_url("/user/repos");

        let payload = serde_json::json!({
            "name": repo_name,
            "private": true,
            "auto_init": true,
            "default_branch": "main"
        });

        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.config.token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to create repo: {}", e)))?;

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(CoreError::Git(format!("Failed to create repo: {}", error)));
        }

        let repo: serde_json::Value = response
            .json()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to parse repo response: {}", e)))?;

        Ok(GitRepo {
            id: repo["id"].as_u64().unwrap_or(0).to_string(),
            name: repo["name"].as_str().unwrap_or(repo_name).to_string(),
            url: repo["html_url"].as_str().unwrap_or("").to_string(),
            clone_url: repo["clone_url"].as_str().unwrap_or("").to_string(),
            ssh_url: repo["ssh_url"].as_str().map(|s| s.to_string()),
            default_branch: repo["default_branch"]
                .as_str()
                .unwrap_or("main")
                .to_string(),
            is_private: repo["private"].as_bool().unwrap_or(true),
            owner: owner.to_string(),
            description: repo["description"].as_str().map(|s| s.to_string()),
        })
    }

    async fn clone_repo(
        &self,
        repo_url: &str,
        local_path: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitRepo> {
        let repo = Repository::init(local_path)
            .map_err(|e| CoreError::Git(format!("Failed to init repo: {}", e)))?;

        let remote = repo
            .remote_add_anonymous(repo_url)
            .map_err(|e| CoreError::Git(format!("Failed to add remote: {}", e)))?;

        remote
            .fetch(&[], None, gix::remote::FetchKind::Tags)
            .map_err(|e| CoreError::Git(format!("Failed to fetch: {}", e)))?;

        let head = repo
            .head()
            .map_err(|e| CoreError::Git(format!("Failed to get head: {}", e)))?;
        let branch_name = head.name().shorten().to_string();

        Ok(GitRepo {
            id: uuid::Uuid::new_v4().to_string(),
            name: Path::new(local_path)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string(),
            url: repo_url.to_string(),
            clone_url: repo_url.to_string(),
            ssh_url: None,
            default_branch: branch_name,
            is_private: false,
            owner: "local".to_string(),
            description: None,
        })
    }

    async fn commit_and_push(
        &self,
        repo: &GitRepo,
        message: &str,
        files: Vec<GitFile>,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitCommit> {
        // For Gitea, we'd typically use the API to create files
        // This is a simplified implementation using local git
        let local_path = format!("/tmp/{}", repo.name);

        let repo_obj = if Path::new(&local_path).exists() {
            Repository::open(&local_path)
                .map_err(|e| CoreError::Git(format!("Failed to open repo: {}", e)))?
        } else {
            self.clone_repo(
                &repo.clone_url,
                &local_path,
                &TenantContext::new("temp".to_string(), "temp".to_string(), "free".to_string()),
            )
            .await?
        };

        // Write files
        for file in files {
            let file_path = Path::new(&local_path).join(&file.path);
            if let Some(parent) = file_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| CoreError::Git(format!("Failed to create dir: {}", e)))?;
            }
            std::fs::write(&file_path, &file.content)
                .map_err(|e| CoreError::Git(format!("Failed to write file: {}", e)))?;
        }

        // Stage all changes
        let mut index = repo_obj
            .index()
            .map_err(|e| CoreError::Git(format!("Failed to get index: {}", e)))?;
        index
            .add_all(["*"].iter(), gix::index::add::Options::default())
            .map_err(|e| CoreError::Git(format!("Failed to stage: {}", e)))?;
        index
            .write()
            .map_err(|e| CoreError::Git(format!("Failed to write index: {}", e)))?;

        // Commit
        let signature = gix::Signature {
            name: "FirstFront AI Brain".into(),
            email: "brain@firstfront.local".into(),
            time: gix::Signature::now(),
        };

        let commit_id = repo_obj
            .commit(message, &signature, &signature, None)
            .map_err(|e| CoreError::Git(format!("Failed to commit: {}", e)))?;

        // Push
        let remote = repo_obj
            .find_remote("origin")
            .map_err(|e| CoreError::Git(format!("Failed to find remote: {}", e)))?;

        let mut push = remote
            .push(
                &[format!(
                    "refs/heads/{}:refs/heads/{}",
                    repo.default_branch, repo.default_branch
                )],
                gix::remote::PushOptions::default(),
            )
            .map_err(|e| CoreError::Git(format!("Failed to push: {}", e)))?;

        push.wait()
            .map_err(|e| CoreError::Git(format!("Push failed: {}", e)))?;

        let commit = repo_obj
            .find_object(commit_id, gix::ObjectType::Commit)
            .map_err(|e| CoreError::Git(format!("Failed to find commit: {}", e)))?;
        let commit = commit.into_commit();

        Ok(GitCommit {
            sha: commit.id.to_string(),
            message: message.to_string(),
            author: GitAuthor {
                name: commit.author.name.to_string(),
                email: commit.author.email.to_string(),
                date: chrono::DateTime::from_timestamp(commit.author.time.seconds, 0)
                    .unwrap_or_default(),
            },
            committer: GitAuthor {
                name: commit.committer.name.to_string(),
                email: commit.committer.email.to_string(),
                date: chrono::DateTime::from_timestamp(commit.committer.time.seconds, 0)
                    .unwrap_or_default(),
            },
            timestamp: chrono::DateTime::from_timestamp(commit.time.seconds, 0).unwrap_or_default(),
            url: format!("{}/{}/commit/{}", repo.url, repo.name, commit.id),
        })
    }

    async fn pull(&self, repo: &GitRepo, _tenant: &TenantContext) -> ProviderResult<()> {
        let local_path = format!("/tmp/{}", repo.name);
        let repo_obj = Repository::open(&local_path)
            .map_err(|e| CoreError::Git(format!("Failed to open repo: {}", e)))?;

        let remote = repo_obj
            .find_remote("origin")
            .map_err(|e| CoreError::Git(format!("Failed to find remote: {}", e)))?;

        remote
            .fetch(&[], None, gix::remote::FetchKind::Tags)
            .map_err(|e| CoreError::Git(format!("Failed to fetch: {}", e)))?;

        // Reset to remote
        let remote_ref = format!("origin/{}", repo.default_branch);
        let remote_oid = repo_obj
            .rev_parse_single(&remote_ref)
            .map_err(|e| CoreError::Git(format!("Failed to parse remote ref: {}", e)))?;

        repo_obj
            .reset(remote_oid, gix::ResetKind::Hard, None)
            .map_err(|e| CoreError::Git(format!("Failed to reset: {}", e)))?;

        Ok(())
    }

    async fn get_file(
        &self,
        repo: &GitRepo,
        path: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<Option<GitFile>> {
        // Use Gitea API
        let owner = repo.owner.clone();
        let url = self.api_url(&format!("/repos/{}/{}/contents/{}", owner, repo.name, path));

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.config.token)
            .send()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to get file: {}", e)))?;

        if response.status().as_u16() == 404 {
            return Ok(None);
        }

        if !response.status().is_success() {
            return Err(CoreError::Git("Failed to get file".into()));
        }

        let file_data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to parse file: {}", e)))?;

        let content_b64 = file_data["content"].as_str().unwrap_or("");
        let content = base64::decode(content_b64.replace('\n', ""))
            .map_err(|e| CoreError::Git(format!("Failed to decode content: {}", e)))?;

        Ok(Some(GitFile {
            path: path.to_string(),
            content,
            mode: Some("100644".to_string()),
            size: file_data["size"].as_u64().unwrap_or(0),
        }))
    }

    async fn list_files(
        &self,
        repo: &GitRepo,
        path: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<Vec<GitFile>> {
        let owner = repo.owner.clone();
        let url = self.api_url(&format!("/repos/{}/{}/contents/{}", owner, repo.name, path));

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.config.token)
            .send()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to list files: {}", e)))?;

        if !response.status().is_success() {
            return Err(CoreError::Git("Failed to list files".into()));
        }

        let files_data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to parse files: {}", e)))?;

        let mut files = Vec::new();
        if let Some(arr) = files_data.as_array() {
            for item in arr {
                if item["type"] == "file" {
                    let content_b64 = item["content"].as_str().unwrap_or("");
                    let content = base64::decode(content_b64.replace('\n', "")).ok();

                    files.push(GitFile {
                        path: item["path"].as_str().unwrap_or("").to_string(),
                        content: content.unwrap_or_default(),
                        mode: Some("100644".to_string()),
                        size: item["size"].as_u64().unwrap_or(0),
                    });
                }
            }
        }

        Ok(files)
    }

    async fn create_branch(
        &self,
        repo: &GitRepo,
        branch_name: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<()> {
        let owner = repo.owner.clone();
        let url = self.api_url(&format!("/repos/{}/{}/git/refs", owner, repo.name));

        // Get current HEAD
        let head_url = self.api_url(&format!(
            "/repos/{}/{}/git/ref/heads/{}",
            owner, repo.name, repo.default_branch
        ));
        let head_response = self
            .client
            .get(&head_url)
            .bearer_auth(&self.config.token)
            .send()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to get HEAD: {}", e)))?;

        let head_data: serde_json::Value = head_response
            .json()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to parse HEAD: {}", e)))?;

        let sha = head_data["object"]["sha"].as_str().unwrap_or("");

        // Create new branch ref
        let payload = serde_json::json!({
            "ref": format!("refs/heads/{}", branch_name),
            "sha": sha
        });

        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.config.token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to create branch: {}", e)))?;

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(CoreError::Git(format!(
                "Failed to create branch: {}",
                error
            )));
        }

        Ok(())
    }

    async fn merge_branch(
        &self,
        repo: &GitRepo,
        from_branch: &str,
        to_branch: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<GitMergeResult> {
        let owner = repo.owner.clone();
        let url = self.api_url(&format!("/repos/{}/{}/merges", owner, repo.name));

        let payload = serde_json::json!({
            "base": to_branch,
            "head": from_branch,
            "commit_message": format!("Merge branch '{}' into '{}'", from_branch, to_branch)
        });

        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.config.token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to merge: {}", e)))?;

        if response.status().as_u16() == 409 {
            // Conflict
            return Ok(GitMergeResult {
                merged: false,
                commit_sha: None,
                conflicts: vec!["Merge conflict".to_string()],
            });
        }

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(CoreError::Git(format!("Failed to merge: {}", error)));
        }

        let merge_data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| CoreError::Git(format!("Failed to parse merge: {}", e)))?;

        Ok(GitMergeResult {
            merged: true,
            commit_sha: merge_data["commit"]["sha"].as_str().map(|s| s.to_string()),
            conflicts: vec![],
        })
    }

    fn provider_name(&self) -> &'static str {
        "gitea"
    }
}

use base64;
use uuid::Uuid;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::GiteaConfig;

    #[tokio::test]
    #[ignore]
    async fn test_gitea_init_repo() {
        let config = GiteaConfig {
            base_url: "http://localhost:3000".to_string(),
            token: "test-token".to_string(),
            username: "testuser".to_string(),
            organization: Some("testorg".to_string()),
        };

        let provider = GiteaProvider::new(&config).await.unwrap();
        let repo = provider
            .init_repo(
                "test-repo",
                &TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string()),
            )
            .await
            .unwrap();

        assert_eq!(repo.name, "test-repo");
        assert!(repo.is_private);
    }
}
