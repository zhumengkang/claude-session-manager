//! Tauri command surface for the read-only Git view. All repository work runs
//! on the blocking pool with a small concurrency limit, a per-command budget
//! and a short-lived summary cache. Nothing here writes to a repository.

use super::engine_git2 as engine;
use super::types::{
    clamp_commit_limit, clamp_commit_offset, is_allowed_external_url, GitCommitDetail,
    GitCommitList, GitError, GitOverview, GitRefs, GitRepositorySearch, GitSummary,
};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;

const SUMMARY_TTL: Duration = Duration::from_secs(60);
const PERMIT_WAIT: Duration = Duration::from_secs(3);
const SUMMARY_BUDGET: Duration = Duration::from_secs(2);
const NESTED_REPOSITORIES_BUDGET: Duration = Duration::from_secs(2);
const OVERVIEW_BUDGET: Duration = Duration::from_secs(5);
const COMMITS_BUDGET: Duration = Duration::from_secs(5);
const COMMIT_BUDGET: Duration = Duration::from_secs(5);
const REFS_BUDGET: Duration = Duration::from_secs(3);
const CACHE_ENTRIES_MAX: usize = 64;

struct CachedSummary {
    value: GitSummary,
    stored_at: Instant,
}

struct GitStateInner {
    permits: Arc<Semaphore>,
    summaries: Mutex<HashMap<String, CachedSummary>>,
}

/// Cheap-to-clone handle used by the async command layer.
#[derive(Clone)]
pub(crate) struct GitState {
    inner: Arc<GitStateInner>,
}

impl GitState {
    fn new() -> Self {
        Self {
            inner: Arc::new(GitStateInner {
                permits: Arc::new(Semaphore::new(4)),
                summaries: Mutex::new(HashMap::new()),
            }),
        }
    }

    fn cached_summary(&self, key: &str) -> Option<GitSummary> {
        let summaries = self.inner.summaries.lock().ok()?;
        let entry = summaries.get(key)?;
        (entry.stored_at.elapsed() <= SUMMARY_TTL).then(|| entry.value.clone())
    }

    fn store_summary(&self, key: String, value: GitSummary) {
        let Ok(mut summaries) = self.inner.summaries.lock() else {
            return;
        };
        if summaries.len() >= CACHE_ENTRIES_MAX {
            summaries.retain(|_, entry| entry.stored_at.elapsed() <= SUMMARY_TTL);
            if summaries.len() >= CACHE_ENTRIES_MAX {
                summaries.clear();
            }
        }
        summaries.insert(
            key,
            CachedSummary {
                value,
                stored_at: Instant::now(),
            },
        );
    }
}

static GIT_STATE: LazyLock<GitState> = LazyLock::new(GitState::new);

async fn run_task<T, F>(budget: Duration, task: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, GitError> + Send + 'static,
{
    let permit = tokio::time::timeout(PERMIT_WAIT, GIT_STATE.inner.permits.clone().acquire_owned())
        .await
        .map_err(|_| GitError::Busy.to_string())?
        .map_err(|_| GitError::Busy.to_string())?;

    let handle = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        task()
    });
    match tokio::time::timeout(budget, handle).await {
        Ok(Ok(result)) => result.map_err(|error| error.to_string()),
        Ok(Err(join_error)) => Err(format!("Git 读取任务失败: {join_error}")),
        Err(_) => Err(GitError::Timeout.to_string()),
    }
}

#[tauri::command]
pub(crate) async fn get_git_summary(
    project_path: String,
    force_refresh: Option<bool>,
) -> Result<GitSummary, String> {
    let key = project_path;
    if force_refresh != Some(true) {
        if let Some(cached) = GIT_STATE.cached_summary(&key) {
            return Ok(cached);
        }
    }
    let task_path = key.clone();
    let summary = run_task(SUMMARY_BUDGET, move || engine::read_summary(&task_path)).await?;
    GIT_STATE.store_summary(key, summary.clone());
    Ok(summary)
}

#[tauri::command]
pub(crate) async fn find_git_repositories(
    project_path: String,
) -> Result<GitRepositorySearch, String> {
    run_task(NESTED_REPOSITORIES_BUDGET, move || {
        engine::find_nested_repositories(&project_path)
    })
    .await
}

#[tauri::command]
pub(crate) async fn get_git_overview(project_path: String) -> Result<GitOverview, String> {
    let key = project_path.clone();
    let overview = run_task(OVERVIEW_BUDGET, move || {
        engine::read_overview(&project_path)
    })
    .await?;
    GIT_STATE.store_summary(key, overview.summary.clone());
    Ok(overview)
}

#[tauri::command]
pub(crate) async fn get_git_commits(
    project_path: String,
    branch: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
    walk_tips: Option<Vec<String>>,
) -> Result<GitCommitList, String> {
    let offset = clamp_commit_offset(offset);
    let limit = clamp_commit_limit(limit);
    run_task(COMMITS_BUDGET, move || {
        engine::read_commits_with_snapshot(
            &project_path,
            branch.as_deref(),
            offset,
            limit,
            walk_tips.as_deref(),
        )
    })
    .await
}

#[tauri::command]
pub(crate) async fn get_git_commit(
    project_path: String,
    oid: String,
) -> Result<GitCommitDetail, String> {
    run_task(COMMIT_BUDGET, move || {
        engine::read_commit_detail(&project_path, &oid)
    })
    .await
}

#[tauri::command]
pub(crate) async fn get_git_refs(project_path: String) -> Result<GitRefs, String> {
    run_task(REFS_BUDGET, move || engine::read_refs(&project_path)).await
}

#[tauri::command]
pub(crate) fn open_external_url(url: String) -> Result<(), String> {
    if !is_allowed_external_url(&url) {
        return Err("只允许打开 GitHub HTTPS 页面".into());
    }
    open::that(&url).map_err(|error| format!("打开链接失败: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::types::{GitHead, GitSummary};

    fn summary(root: &str) -> GitSummary {
        GitSummary {
            repo_root: root.into(),
            is_bare: false,
            is_worktree: false,
            is_shallow: false,
            head: GitHead {
                state: "branch".into(),
                branch: Some("main".into()),
                oid: None,
                short_oid: None,
                summary: None,
                committed_at: None,
            },
            github: None,
            github_association: "unresolved".into(),
        }
    }

    #[test]
    fn summary_cache_hits_within_ttl_and_misses_after() {
        let state = GitState::new();
        state.store_summary("/tmp/example".into(), summary("/tmp/example"));
        assert_eq!(
            state.cached_summary("/tmp/example").unwrap().repo_root,
            "/tmp/example"
        );
        assert!(state.cached_summary("/tmp/other").is_none());

        {
            let mut summaries = state.inner.summaries.lock().unwrap();
            summaries.get_mut("/tmp/example").unwrap().stored_at =
                Instant::now() - SUMMARY_TTL - Duration::from_secs(1);
        }
        assert!(state.cached_summary("/tmp/example").is_none());
    }

    #[test]
    fn cache_does_not_grow_past_its_bound() {
        let state = GitState::new();
        for index in 0..(CACHE_ENTRIES_MAX + 10) {
            let key = format!("/tmp/project-{index}");
            state.store_summary(key.clone(), summary(&key));
        }
        assert!(state.inner.summaries.lock().unwrap().len() <= CACHE_ENTRIES_MAX);
    }

    #[cfg(not(windows))]
    #[tokio::test]
    async fn summary_cache_distinguishes_whitespace_only_path_differences() {
        let root =
            std::env::temp_dir().join(format!("csm-git-command-whitespace-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let plain = root.join("repo");
        let spaced = root.join("repo ");
        git2::Repository::init(&plain).unwrap();
        git2::Repository::init(&spaced).unwrap();

        let plain_summary = get_git_summary(plain.to_string_lossy().to_string(), None).await;
        let spaced_summary = get_git_summary(spaced.to_string_lossy().to_string(), None).await;
        std::fs::remove_dir_all(&root).unwrap();

        let plain_summary = plain_summary.unwrap();
        let spaced_summary = spaced_summary.unwrap();
        assert_ne!(plain_summary.repo_root, spaced_summary.repo_root);
        assert!(plain_summary.repo_root.ends_with("repo"));
        assert!(spaced_summary.repo_root.ends_with("repo "));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn summary_rejects_win32_trailing_space_aliases_before_caching() {
        let root = std::env::temp_dir().join(format!(
            "csm-git-command-windows-alias-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let plain = root.join("repo");
        git2::Repository::init(&plain).unwrap();

        let plain_summary = get_git_summary(plain.to_string_lossy().to_string(), None).await;
        let alias_result =
            get_git_summary(root.join("repo ").to_string_lossy().to_string(), None).await;
        std::fs::remove_dir_all(&root).unwrap();

        assert_eq!(
            alias_result.unwrap_err(),
            GitError::InvalidProjectPath.to_string()
        );
        assert!(plain_summary.unwrap().repo_root.ends_with("repo"));
    }

    #[tokio::test]
    async fn forced_summary_refresh_revalidates_an_externally_moved_head() {
        fn commit(repo: &git2::Repository, message: &str, seconds: i64) -> String {
            std::fs::write(repo.workdir().unwrap().join("tracked.txt"), message).unwrap();
            let mut index = repo.index().unwrap();
            index.add_path(std::path::Path::new("tracked.txt")).unwrap();
            index.write().unwrap();
            let tree_id = index.write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            let parents: Vec<git2::Commit<'_>> = repo
                .head()
                .ok()
                .and_then(|head| head.peel_to_commit().ok())
                .into_iter()
                .collect();
            let parent_refs: Vec<&git2::Commit<'_>> = parents.iter().collect();
            let signature = git2::Signature::new(
                "Test User",
                "test@example.com",
                &git2::Time::new(seconds, 0),
            )
            .unwrap();
            repo.commit(
                Some("HEAD"),
                &signature,
                &signature,
                message,
                &tree,
                &parent_refs,
            )
            .unwrap()
            .to_string()
        }

        let root =
            std::env::temp_dir().join(format!("csm-git-command-refresh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let repo = git2::Repository::init(&root).unwrap();
        let path = root.to_string_lossy().to_string();
        let first = commit(&repo, "first", 1_700_000_000);
        let initial = get_git_summary(path.clone(), None).await.unwrap();
        assert_eq!(initial.head.oid.as_deref(), Some(first.as_str()));

        let second = commit(&repo, "second", 1_700_000_100);
        let cached = get_git_summary(path.clone(), None).await.unwrap();
        assert_eq!(cached.head.oid.as_deref(), Some(first.as_str()));
        let fresh = get_git_summary(path.clone(), Some(true)).await.unwrap();
        assert_eq!(fresh.head.oid.as_deref(), Some(second.as_str()));

        drop(repo);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
