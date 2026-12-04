//! Read-only libgit2 adapter. This is the only module that imports `git2`
//! directly, which keeps repository access auditable and out of the UI layer.

use super::types::{
    parse_github_remote, sanitize_remote_url, sanitize_text, short_oid, GitBranchRef,
    GitCommitDetail, GitCommitList, GitCommitSummary, GitError, GitFileChange, GitHead, GitHubRepo,
    GitOverview, GitRefs, GitRemote, GitRemoteUrl, GitRepoCandidate, GitRepositorySearch,
    GitStatusCounts, GitSummary, GitTagRef, GitUpstream, GIT_COMMIT_FILE_MAX,
    GIT_COMMIT_MESSAGE_MAX_BYTES, GIT_COMMIT_OFFSET_MAX, GIT_COMMIT_PAGE_MAX, GIT_REF_MAX,
    GIT_TEXT_FIELD_MAX_BYTES,
};
use git2::{
    BranchType, Commit, Delta, ErrorCode, Oid, Repository, RepositoryOpenFlags, RepositoryState,
    Sort, Status, StatusOptions,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn map_io_error(error: std::io::Error) -> GitError {
    match error.kind() {
        std::io::ErrorKind::NotFound => GitError::InvalidProjectPath,
        std::io::ErrorKind::PermissionDenied => GitError::PermissionDenied,
        _ => GitError::Io(error.to_string()),
    }
}

fn canonicalize_existing_dir(raw: &str) -> Result<PathBuf, GitError> {
    // Leading/trailing spaces can be legal path characters. Only use a trimmed
    // view to reject an all-whitespace input; never resolve a different, trimmed path.
    if raw.trim().is_empty() || raw.contains('\0') {
        return Err(GitError::InvalidProjectPath);
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use std::path::Component;

        let path = Path::new(raw);
        let is_verbatim = matches!(
            path.components().next(),
            Some(Component::Prefix(prefix)) if prefix.kind().is_verbatim()
        );
        // Non-verbatim Win32 paths silently drop trailing spaces and dots from
        // each component. Reject those aliases instead of opening another repo.
        if !is_verbatim
            && path.components().any(|component| match component {
                Component::Normal(part) => part
                    .encode_wide()
                    .last()
                    .is_some_and(|unit| unit == 32 || unit == 46),
                _ => false,
            })
        {
            return Err(GitError::InvalidProjectPath);
        }
    }
    let canonical = std::fs::canonicalize(Path::new(raw)).map_err(map_io_error)?;
    if !canonical.is_dir() {
        return Err(GitError::InvalidProjectPath);
    }
    Ok(canonical)
}

fn map_open_error(error: git2::Error) -> GitError {
    if error.code() == ErrorCode::NotFound {
        return GitError::NotRepository;
    }
    let message = error.message().to_ascii_lowercase();
    if message.contains("permission denied")
        || message.contains("access denied")
        || message.contains("not permitted")
    {
        return GitError::PermissionDenied;
    }
    GitError::RepositoryCorrupt(error.message().to_string())
}

fn map_git_error(error: git2::Error) -> GitError {
    match error.code() {
        ErrorCode::NotFound => GitError::NotFound(error.message().to_string()),
        ErrorCode::UnbornBranch => GitError::InvalidArgument("仓库还没有提交".into()),
        _ => GitError::RepositoryCorrupt(error.message().to_string()),
    }
}

fn open_repository_with_ceiling(
    project_path: &str,
    home: Option<&Path>,
) -> Result<Repository, GitError> {
    let canonical = canonicalize_existing_dir(project_path)?;
    let home = home.and_then(|home| std::fs::canonicalize(home).ok());
    let is_home = home.as_ref().is_some_and(|home| canonical == *home);
    let ceilings = match &home {
        Some(home) if !is_home && canonical.starts_with(home) => vec![home.clone()],
        _ => Vec::new(),
    };
    let flags = if is_home {
        // The home directory itself is a valid repository root, but it must not
        // inherit a repository from a parent outside the user's home ceiling.
        RepositoryOpenFlags::NO_SEARCH
    } else {
        RepositoryOpenFlags::empty()
    };
    let repo = Repository::open_ext(&canonical, flags, &ceilings).map_err(map_open_error)?;

    // Guard against a ceiling-dir implementation that still checks the ceiling
    // itself: a project below home must not inherit a repository rooted at home.
    if let Some(home) = home.as_ref() {
        if let Some(workdir) = repo.workdir() {
            if let Ok(workdir) = std::fs::canonicalize(workdir) {
                if (is_home && workdir != *home) || (!is_home && workdir == *home) {
                    return Err(GitError::NotRepository);
                }
            }
        }
    }
    Ok(repo)
}

fn open_repository(project_path: &str) -> Result<Repository, GitError> {
    let home = dirs::home_dir();
    open_repository_with_ceiling(project_path, home.as_deref())
}

pub(crate) fn display_path(path: &Path) -> String {
    #[allow(unused_mut)]
    let mut text = path.to_string_lossy().to_string();
    #[cfg(windows)]
    {
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            text = format!(r"\\{rest}");
        } else if let Some(rest) = text.strip_prefix(r"\\?\") {
            text = rest.to_string();
        }
    }
    // Do not turn a filesystem root such as `C:\` into the different-looking
    // `C:` when removing display-only trailing separators.
    if path.parent().is_none() {
        return text;
    }
    let trimmed = text.trim_end_matches(|ch: char| {
        ch == std::path::MAIN_SEPARATOR || (cfg!(windows) && ch == '/')
    });
    if trimmed.is_empty() {
        text
    } else {
        trimmed.to_string()
    }
}

fn repository_root(repo: &Repository) -> PathBuf {
    repo.workdir()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| repo.path().to_path_buf())
}

fn read_head(repo: &Repository) -> Result<GitHead, GitError> {
    match repo.head() {
        Ok(head) => {
            let detached = repo.head_detached().unwrap_or(false);
            let oid = head.target().map(|oid| oid.to_string());
            let commit = head.peel_to_commit().ok();
            let summary = commit
                .as_ref()
                .and_then(|commit| commit.summary().ok().flatten())
                .map(|summary| sanitize_text(summary, 200));
            Ok(GitHead {
                state: if detached { "detached" } else { "branch" }.into(),
                branch: if detached {
                    None
                } else {
                    head.shorthand().ok().map(str::to_string)
                },
                short_oid: oid.as_deref().map(short_oid),
                oid,
                summary,
                committed_at: commit.as_ref().map(|commit| commit.time().seconds()),
            })
        }
        Err(error) if error.code() == ErrorCode::UnbornBranch => {
            let branch = repo
                .find_reference("HEAD")
                .ok()
                .and_then(|head| head.symbolic_target().ok().flatten().map(str::to_string))
                .and_then(|target| target.strip_prefix("refs/heads/").map(str::to_string));
            Ok(GitHead {
                state: "unborn".into(),
                branch,
                oid: None,
                short_oid: None,
                summary: None,
                committed_at: None,
            })
        }
        Err(error) => Err(map_git_error(error)),
    }
}

fn raw_config_value(config: &git2::Config, key: &[u8]) -> Result<Option<String>, ()> {
    let mut entries = config.entries(None).map_err(|_| ())?;
    // Config iteration is ordered; retaining the last match follows Git's
    // usual last-value-wins behavior for single-valued remote settings.
    let mut found = None;
    while let Some(entry) = entries.next() {
        let entry = entry.map_err(|_| ())?;
        if entry.name_bytes() == key {
            found = Some(entry.has_value().then(|| entry.value_bytes().to_vec()));
        }
    }
    match found {
        None => Ok(None),
        Some(None) => Err(()),
        Some(Some(value)) => String::from_utf8(value).map(Some).map_err(|_| ()),
    }
}

fn same_github_repo(left: &GitHubRepo, right: &GitHubRepo) -> bool {
    left.web_url.eq_ignore_ascii_case(&right.web_url)
}

#[derive(Debug, Default)]
struct RemoteUrlConfig {
    /// All configured `remote.<name>.url` values, in config order.
    fetch_urls: Vec<String>,
    /// All configured `remote.<name>.pushurl` values, in config order.
    push_urls: Vec<String>,
    fetch_error: bool,
    push_error: bool,
}

impl RemoteUrlConfig {
    fn readable(&self) -> bool {
        !self.fetch_error && !self.push_error
    }

    fn effective_push_urls(&self) -> Vec<&str> {
        if self.push_urls.is_empty() {
            self.fetch_urls.iter().map(String::as_str).collect()
        } else {
            self.push_urls.iter().map(String::as_str).collect()
        }
    }
}

fn read_remote_url_config(repo: &Repository, name: &str) -> Result<RemoteUrlConfig, ()> {
    // A configured remote can have only pushurl values. libgit2 may not expose
    // such a remote through find_remote, so treat that handle as an optional
    // enhancement for insteadOf/url rewrites and read the raw config either way.
    let remote = repo.find_remote(name).ok();
    let config = repo.config().map_err(|_| ())?.snapshot().map_err(|_| ())?;
    let fetch_key = format!("remote.{name}.url");
    let push_key = format!("remote.{name}.pushurl");
    let mut result = RemoteUrlConfig::default();
    let mut entries = config.entries(None).map_err(|_| ())?;
    while let Some(entry) = entries.next() {
        let entry = entry.map_err(|_| ())?;
        let key = entry.name_bytes();
        let is_fetch = key == fetch_key.as_bytes();
        let is_push = key == push_key.as_bytes();
        if !is_fetch && !is_push {
            continue;
        }
        if !entry.has_value() {
            if is_fetch {
                result.fetch_error = true;
            } else {
                result.push_error = true;
            }
            continue;
        }
        let value = entry.value_bytes();
        let Ok(value) = std::str::from_utf8(value) else {
            if is_fetch {
                result.fetch_error = true;
            } else {
                result.push_error = true;
            }
            continue;
        };
        if value.is_empty() {
            if is_fetch {
                result.fetch_error = true;
            } else {
                result.push_error = true;
            }
            continue;
        }
        if is_fetch {
            result.fetch_urls.push(value.to_string());
        } else {
            result.push_urls.push(value.to_string());
        }
    }

    // libgit2 applies insteadOf/url rewrites to the single-value accessors.
    // Preserve those rewrites for the common single-value case, while keeping
    // every raw value when a remote is intentionally multi-valued.
    if result.fetch_urls.len() == 1 {
        if let Some(remote) = remote.as_ref() {
            if let Ok(url) = remote.url() {
                if !url.is_empty() {
                    result.fetch_urls[0] = url.to_string();
                }
            }
        }
    }
    if result.push_urls.len() == 1 {
        if let Some(remote) = remote.as_ref() {
            match remote.pushurl() {
                Ok(Some(url)) if !url.is_empty() => {
                    result.push_urls[0] = url.to_string();
                }
                Err(_) => result.push_error = true,
                _ => {}
            }
        }
    }
    if result.fetch_urls.is_empty() && !result.fetch_error {
        if let Some(remote) = remote.as_ref() {
            if let Ok(url) = remote.url() {
                if !url.is_empty() {
                    result.fetch_urls.push(url.to_string());
                }
            }
        }
    }
    if result.push_urls.is_empty() && !result.push_error {
        if let Some(remote) = remote.as_ref() {
            match remote.pushurl() {
                Ok(Some(url)) if !url.is_empty() => result.push_urls.push(url.to_string()),
                Err(_) => result.push_error = true,
                _ => {}
            }
        }
    }
    Ok(result)
}

#[derive(Debug, Clone)]
struct RemoteGithubInfo {
    readable: bool,
    fetch_primary: Option<GitHubRepo>,
    push_github: Vec<GitHubRepo>,
    push_all_github: bool,
    push_same_github: bool,
}

fn remote_github_info(repo: &Repository, name: &str) -> Option<RemoteGithubInfo> {
    let config = read_remote_url_config(repo, name).ok()?;
    let fetch_primary = config
        .fetch_urls
        .first()
        .and_then(|url| parse_github_remote(url));
    let push_targets = config.effective_push_urls();
    let push_github: Vec<GitHubRepo> = push_targets
        .iter()
        .filter_map(|url| parse_github_remote(url))
        .collect();
    let push_all_github = !push_targets.is_empty() && push_github.len() == push_targets.len();
    let push_same_github = push_all_github
        && push_github
            .iter()
            .all(|candidate| same_github_repo(&push_github[0], candidate));
    Some(RemoteGithubInfo {
        readable: config.readable(),
        fetch_primary,
        push_github,
        push_all_github,
        push_same_github,
    })
}

fn configured_remote_name(repo: &Repository) -> Result<Option<String>, ()> {
    let config = repo.config().map_err(|_| ())?.snapshot().map_err(|_| ())?;
    let head = repo.find_reference("HEAD").map_err(|_| ())?;
    let branch = head
        .symbolic_target_bytes()
        .and_then(|target| target.strip_prefix(b"refs/heads/").map(<[u8]>::to_vec));
    let read = |key: &str| -> Result<Option<String>, ()> {
        match config.get_bytes(key) {
            Ok(value) => std::str::from_utf8(value)
                .map(str::to_string)
                .map(Some)
                .map_err(|_| ()),
            Err(error) if error.code() == ErrorCode::NotFound => Ok(None),
            Err(_) => Err(()),
        }
    };
    let read_branch = |branch: &[u8], normalized_suffix: &str| -> Result<Option<String>, ()> {
        if let Ok(branch) = std::str::from_utf8(branch) {
            // libgit2 normalizes the variable part of a config key itself.
            return read(&format!("branch.{branch}.{normalized_suffix}"));
        }
        // A lossy branch name cannot address its own configuration. Match the
        // normalized raw key bytes instead, preserving case-sensitive subsection
        // bytes and the lower-cased variable name used by libgit2.
        let mut key = b"branch.".to_vec();
        key.extend_from_slice(branch);
        key.push(b'.');
        key.extend_from_slice(normalized_suffix.as_bytes());
        raw_config_value(&config, &key)
    };
    if let Some(branch) = branch.as_deref() {
        if let Some(name) = read_branch(branch, "pushremote")? {
            return Ok(Some(name));
        }
    }
    if let Some(name) = read("remote.pushDefault")? {
        return Ok(Some(name));
    }
    match branch.as_deref() {
        Some(branch) => read_branch(branch, "remote"),
        None => Ok(None),
    }
}

fn github_remote_named(repo: &Repository, name: &str) -> Option<GitHubRepo> {
    let info = remote_github_info(repo, name)?;
    // An explicit branch association is a push destination. Only claim a
    // GitHub repository when every effective push target is readable and
    // resolves to the same GitHub repository. A split, a mirror list, a
    // non-GitHub target or an unreadable pushurl must not be collapsed into
    // one confident button.
    if !info.readable || !info.push_all_github || !info.push_same_github {
        return None;
    }
    info.push_github.into_iter().next()
}

fn pick_unique_github_remote(repo: &Repository) -> Option<GitHubRepo> {
    let names = repo.remotes().ok()?;
    let mut selected: Option<GitHubRepo> = None;
    let mut push_github: Vec<GitHubRepo> = Vec::new();
    for item in names.iter() {
        // An unreadable name or URL makes the remote inventory incomplete. Do
        // not turn a partial inventory into a confident GitHub destination.
        let Ok(Some(name)) = item else {
            return None;
        };
        let info = remote_github_info(repo, name)?;
        if !info.readable {
            return None;
        }
        if let Some(fetch) = info.fetch_primary {
            if let Some(current) = selected.as_ref() {
                if !same_github_repo(current, &fetch) {
                    return None;
                }
            } else {
                selected = Some(fetch);
            }
        }
        push_github.extend(info.push_github);
    }
    let selected = selected?;
    // A GitHub push target that differs from the unique fetch repository is a
    // real ambiguity, not a reason to prefer either URL silently.
    if push_github
        .iter()
        .any(|candidate| !same_github_repo(&selected, candidate))
    {
        return None;
    }
    Some(selected)
}

fn github_association(repo: &Repository) -> (Option<GitHubRepo>, &'static str) {
    // `origin` is only a conventional name, not evidence of where this branch
    // was pushed. Honor explicit branch/push configuration when it exists;
    // otherwise fall back only when every GitHub remote names the same repo.
    match configured_remote_name(repo) {
        Ok(Some(name)) => (github_remote_named(repo, &name), "explicit"),
        Ok(None) => {
            let github = pick_unique_github_remote(repo);
            let state = if github.is_some() {
                "unique"
            } else {
                "unresolved"
            };
            (github, state)
        }
        // An unreadable explicit setting is not equivalent to an absent one.
        // Never bypass it and guess another repository.
        Err(()) => (None, "unreadable"),
    }
}

fn pick_github_remote(repo: &Repository) -> Option<GitHubRepo> {
    github_association(repo).0
}

fn build_summary(repo: &Repository) -> Result<GitSummary, GitError> {
    let (github, association) = github_association(repo);
    Ok(GitSummary {
        repo_root: display_path(&repository_root(repo)),
        is_bare: repo.is_bare(),
        is_worktree: repo.is_worktree(),
        is_shallow: repo.is_shallow(),
        head: read_head(repo)?,
        github,
        github_association: association.into(),
    })
}

pub(crate) fn read_summary(project_path: &str) -> Result<GitSummary, GitError> {
    let repo = open_repository(project_path)?;
    build_summary(&repo)
}

const NESTED_REPOSITORY_MAX: usize = 30;
const NESTED_SCAN_DIR_MAX: usize = 2000;
const NESTED_SCAN_DEPTH: usize = 3;

fn is_skipped_nested_dir(name: &str) -> bool {
    name.starts_with('.')
        || ["node_modules", "target", "dist", "build", "vendor"]
            .iter()
            .any(|skip| name.eq_ignore_ascii_case(skip))
}

fn repository_candidate(repo: &Repository, root: &Path) -> Option<GitRepoCandidate> {
    let repo_name = root.file_name().and_then(|value| value.to_str())?;
    let head = read_head(repo).ok();
    let mut branch = head.as_ref().and_then(|head| head.branch.clone());
    let mut head_short_oid = head.as_ref().and_then(|head| head.short_oid.clone());
    let mut has_commits = head.as_ref().is_some_and(|head| head.oid.is_some());

    // An unborn HEAD does not mean the repository is empty: another local
    // branch may still contain commits. Use one of those branches for the
    // candidate metadata so the chooser and auto-selection do not hide it.
    if !has_commits {
        let mut fallbacks = Vec::new();
        if let Ok(branches) = repo.branches(Some(BranchType::Local)) {
            for branch in branches.flatten().map(|(branch, _)| branch) {
                let Some(oid) = branch.get().target() else {
                    continue;
                };
                if repo.find_commit(oid).is_err() {
                    continue;
                }
                let Ok(name) = branch.name() else {
                    continue;
                };
                let Some(name) = name else {
                    continue;
                };
                fallbacks.push((name.to_string(), short_oid(&oid.to_string())));
            }
        }
        fallbacks.sort_by(|left, right| left.0.cmp(&right.0));
        if let Some((fallback_branch, fallback_oid)) = fallbacks.into_iter().next() {
            branch = Some(fallback_branch);
            head_short_oid = Some(fallback_oid);
            has_commits = true;
        }
    }

    Some(GitRepoCandidate {
        path: display_path(root),
        name: repo_name.to_string(),
        branch,
        short_oid: head_short_oid,
        has_commits,
        github: pick_github_remote(repo),
    })
}

fn collect_nested_repositories(
    directory: &Path,
    depth: usize,
    home: Option<&Path>,
    inspected: &mut usize,
    candidates: &mut Vec<(usize, GitRepoCandidate)>,
    truncated: &mut bool,
) {
    if depth > NESTED_SCAN_DEPTH {
        return;
    }
    if *inspected >= NESTED_SCAN_DIR_MAX || candidates.len() >= NESTED_REPOSITORY_MAX {
        *truncated = true;
        return;
    }
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => {
            *truncated = true;
            return;
        }
    };
    for entry in entries {
        if *inspected >= NESTED_SCAN_DIR_MAX || candidates.len() >= NESTED_REPOSITORY_MAX {
            *truncated = true;
            break;
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                *truncated = true;
                continue;
            }
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => {
                *truncated = true;
                continue;
            }
        };
        if !file_type.is_dir() {
            continue;
        }
        *inspected += 1;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            *truncated = true;
            continue;
        };
        if is_skipped_nested_dir(name) {
            continue;
        }
        let child = entry.path();
        if child.join(".git").exists() {
            let repo = match open_repository_with_ceiling(&child.to_string_lossy(), home) {
                Ok(repo) => repo,
                Err(_) => {
                    *truncated = true;
                    continue;
                }
            };
            // The presence of `.git` makes this child a repository root. Verify
            // that libgit2 did not silently resolve an enclosing repository.
            let root = repository_root(&repo);
            let same_root = std::fs::canonicalize(&root)
                .ok()
                .zip(std::fs::canonicalize(&child).ok())
                .is_some_and(|(root, child)| root == child);
            if !same_root {
                *truncated = true;
                continue;
            }
            let Some(candidate) = repository_candidate(&repo, &root) else {
                *truncated = true;
                continue;
            };
            candidates.push((depth, candidate));
            continue;
        }
        if depth < NESTED_SCAN_DEPTH {
            collect_nested_repositories(&child, depth + 1, home, inspected, candidates, truncated);
        }
    }
}

/// Finds repositories at most three levels below `project_path`. The panel
/// only calls this when the project itself is not inside a repository, so a
/// nested worktree, a delivery tree, or a multi-repository workspace can still
/// be inspected. Only directory names, `.git` presence and repository HEAD /
/// remote metadata are read; nothing is initialized or written, and symlinked
/// directories are ignored.
pub(crate) fn find_nested_repositories(
    project_path: &str,
) -> Result<GitRepositorySearch, GitError> {
    let canonical = canonicalize_existing_dir(project_path)?;
    let home = dirs::home_dir();
    if open_repository_with_ceiling(project_path, home.as_deref()).is_ok() {
        return Ok(GitRepositorySearch {
            candidates: Vec::new(),
            truncated: false,
        });
    }

    let mut candidates = Vec::new();
    let mut inspected = 0usize;
    let mut truncated = false;
    collect_nested_repositories(
        &canonical,
        1,
        home.as_deref(),
        &mut inspected,
        &mut candidates,
        &mut truncated,
    );
    candidates.sort_by(|(left_depth, left), (right_depth, right)| {
        left_depth
            .cmp(right_depth)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.name.cmp(&right.name))
    });
    Ok(GitRepositorySearch {
        candidates: candidates
            .into_iter()
            .map(|(_, candidate)| candidate)
            .collect(),
        truncated,
    })
}

fn read_status(repo: &Repository) -> Result<Option<GitStatusCounts>, GitError> {
    if repo.is_bare() || repo.workdir().is_none() {
        return Ok(None);
    }
    let mut options = StatusOptions::new();
    options
        .include_untracked(true)
        .include_ignored(false)
        .recurse_untracked_dirs(false)
        // libgit2 disables rename detection by default (unlike `git status`): without
        // these a pure `git mv` counts as a separate deletion plus addition in the index
        // and as a deletion plus an untracked file in the worktree. The Renamed status
        // checks below are unreachable unless detection is enabled.
        .renames_head_to_index(true)
        .renames_index_to_workdir(true);
    let statuses = repo.statuses(Some(&mut options)).map_err(map_git_error)?;
    let mut counts = GitStatusCounts {
        staged: 0,
        unstaged: 0,
        untracked: 0,
        conflicted: 0,
    };
    for entry in statuses.iter() {
        let status = entry.status();
        if status.contains(Status::CONFLICTED) {
            counts.conflicted += 1;
            continue;
        }
        if status.intersects(
            Status::INDEX_NEW
                | Status::INDEX_MODIFIED
                | Status::INDEX_DELETED
                | Status::INDEX_RENAMED
                | Status::INDEX_TYPECHANGE,
        ) {
            counts.staged += 1;
        }
        if status.intersects(
            Status::WT_MODIFIED
                | Status::WT_DELETED
                | Status::WT_RENAMED
                | Status::WT_TYPECHANGE
                | Status::WT_UNREADABLE,
        ) {
            counts.unstaged += 1;
        }
        if status.contains(Status::WT_NEW) {
            counts.untracked += 1;
        }
    }
    Ok(Some(counts))
}

fn read_upstream(repo: &Repository) -> Option<GitUpstream> {
    let head = repo.head().ok()?;
    if repo.head_detached().unwrap_or(true) {
        return None;
    }
    let branch_name = head.shorthand().ok()?.to_string();
    let branch = repo.find_branch(&branch_name, BranchType::Local).ok()?;
    let upstream = branch.upstream().ok()?;
    let upstream_oid = upstream.get().target()?;
    let local_oid = branch.get().target()?;
    let (ahead, behind) = repo.graph_ahead_behind(local_oid, upstream_oid).ok()?;
    let name = upstream.name().ok().flatten()?.to_string();
    let oid = upstream_oid.to_string();
    Some(GitUpstream {
        name,
        short_oid: short_oid(&oid),
        oid,
        ahead,
        behind,
    })
}

fn read_stash_count(repo: &mut Repository) -> Option<usize> {
    let mut count = 0usize;
    repo.stash_foreach(|_, _, _| {
        count += 1;
        true
    })
    .ok()?;
    Some(count)
}

const GIT_REMOTE_MAX: usize = 32;

struct GitRemoteRead {
    remotes: Vec<GitRemote>,
    truncated: bool,
    error: Option<String>,
}

fn remote_endpoints(urls: &[String]) -> (Vec<GitRemoteUrl>, bool) {
    let mut endpoints = Vec::new();
    let mut display_error = false;
    for raw in urls {
        match sanitize_remote_url(raw) {
            Some(url) => endpoints.push(GitRemoteUrl {
                url,
                github: parse_github_remote(raw),
            }),
            None => display_error = true,
        }
    }
    (endpoints, display_error)
}

fn read_remotes(repo: &Repository) -> GitRemoteRead {
    let raw_names = match repo.remotes() {
        Ok(names) => names,
        Err(_) => {
            return GitRemoteRead {
                remotes: Vec::new(),
                truncated: false,
                error: Some("远程配置读取失败".into()),
            };
        }
    };
    let mut failed = false;
    let mut names = Vec::new();
    for item in raw_names.iter() {
        match item {
            Ok(Some(name)) => names.push(name),
            _ => failed = true,
        }
    }
    // Apply the display cap only after making origin the first candidate. The
    // old raw-config order could omit origin before the final sort.
    names.sort_by(|left, right| (*left != "origin", *left).cmp(&(*right != "origin", *right)));
    let mut remotes = Vec::new();
    let mut truncated = false;
    for name in names {
        if remotes.len() >= GIT_REMOTE_MAX {
            truncated = true;
            break;
        }
        let config = match read_remote_url_config(repo, name) {
            Ok(config) => config,
            Err(()) => {
                failed = true;
                continue;
            }
        };
        let (fetch_urls, fetch_display_error) = remote_endpoints(&config.fetch_urls);
        let (push_urls, push_display_error) = if config.push_error {
            // An unreadable pushurl is not evidence that the fetch URL is the
            // push destination. Keep it out of the push column instead of
            // silently presenting fetch as push.
            (Vec::new(), false)
        } else if config.push_urls.is_empty() {
            (fetch_urls.clone(), false)
        } else {
            remote_endpoints(&config.push_urls)
        };
        let urls_error =
            if config.fetch_error || config.push_error || fetch_display_error || push_display_error
            {
                failed = true;
                Some("部分远程 URL 无法读取或显示".into())
            } else {
                None
            };
        if fetch_urls.is_empty() && push_urls.is_empty() {
            failed = true;
            continue;
        }
        let display_url = fetch_urls
            .first()
            .or_else(|| push_urls.first())
            .map(|endpoint| endpoint.url.clone())
            .unwrap_or_default();
        let github = fetch_urls
            .first()
            .and_then(|endpoint| endpoint.github.clone());
        remotes.push(GitRemote {
            name: name.to_string(),
            display_url,
            github,
            fetch_urls,
            push_urls,
            urls_error,
        });
    }
    remotes.sort_by(|left, right| {
        (left.name != "origin", left.name.as_str())
            .cmp(&(right.name != "origin", right.name.as_str()))
    });
    GitRemoteRead {
        remotes,
        truncated,
        error: failed.then(|| "部分远程配置无法读取，列表可能不完整".into()),
    }
}

fn repository_state_name(state: RepositoryState) -> &'static str {
    match state {
        RepositoryState::Clean => "clean",
        RepositoryState::Merge => "merge",
        RepositoryState::Revert | RepositoryState::RevertSequence => "revert",
        RepositoryState::CherryPick | RepositoryState::CherryPickSequence => "cherry-pick",
        RepositoryState::Bisect => "bisect",
        RepositoryState::Rebase
        | RepositoryState::RebaseInteractive
        | RepositoryState::RebaseMerge => "rebase",
        RepositoryState::ApplyMailbox | RepositoryState::ApplyMailboxOrRebase => "apply",
    }
}

pub(crate) fn read_overview(project_path: &str) -> Result<GitOverview, GitError> {
    let mut repo = open_repository(project_path)?;
    let summary = build_summary(&repo)?;
    let upstream = read_upstream(&repo);
    let (status, status_error) = match read_status(&repo) {
        Ok(status) => (status, None),
        Err(error) => (None, Some(error.to_string())),
    };
    let stash_count = read_stash_count(&mut repo);
    let state = repository_state_name(repo.state()).to_string();
    let GitRemoteRead {
        remotes,
        truncated: remotes_truncated,
        error: remotes_error,
    } = read_remotes(&repo);
    Ok(GitOverview {
        summary,
        upstream,
        status,
        status_error,
        stash_count,
        state,
        remotes,
        remotes_truncated,
        remotes_error,
    })
}

fn fallback_summary(commit: &Commit<'_>) -> String {
    let message = String::from_utf8_lossy(commit.message_bytes());
    let first = message
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    sanitize_text(first, 200)
}

fn summarize_commit(commit: &Commit<'_>, badges: &HashMap<Oid, Vec<String>>) -> GitCommitSummary {
    let oid = commit.id();
    let oid_text = oid.to_string();
    let author = commit.author();
    let parents: Vec<String> = commit
        .parent_ids()
        .map(|parent| parent.to_string())
        .collect();
    let summary = commit
        .summary()
        .ok()
        .flatten()
        .map(|summary| sanitize_text(summary, 200))
        .filter(|summary| !summary.is_empty())
        .unwrap_or_else(|| fallback_summary(commit));
    GitCommitSummary {
        short_oid: short_oid(&oid_text),
        oid: oid_text,
        summary,
        author_name: sanitize_text(&String::from_utf8_lossy(author.name_bytes()), 120),
        authored_at: author.when().seconds(),
        parents,
        refs: badges.get(&oid).cloned().unwrap_or_default(),
    }
}

fn collect_ref_badges(repo: &Repository) -> HashMap<Oid, Vec<String>> {
    let mut badges: HashMap<Oid, Vec<String>> = HashMap::new();
    let mut push = |oid: Oid, label: String| {
        let list = badges.entry(oid).or_default();
        if !list.contains(&label) && list.len() < 8 {
            list.push(label);
        }
    };
    if let Ok(head) = repo.head() {
        if let Some(oid) = head.target() {
            push(oid, "HEAD".to_string());
        }
    }
    // Match the bounded refs view. The UI's refs-truncated notice also covers
    // badges, so a large repository never causes an unbounded hidden scan here.
    if let Ok(branches) = repo.branches(Some(BranchType::Local)) {
        for next in branches.take(GIT_REF_MAX) {
            let Ok((branch, _)) = next else {
                continue;
            };
            if let Some(oid) = branch.get().target() {
                let label = String::from_utf8_lossy(branch.name_bytes().unwrap_or(b"branch"));
                push(oid, label.into_owned());
            }
        }
    }
    if let Ok(tags) = repo.references_glob("refs/tags/*") {
        for next in tags.take(GIT_REF_MAX) {
            let Ok(reference) = next else {
                continue;
            };
            let Ok(name) = reference.name() else {
                continue;
            };
            let label = name.strip_prefix("refs/tags/").unwrap_or(name);
            if let Ok(commit) = reference.peel_to_commit() {
                push(commit.id(), format!("tag:{label}"));
            }
        }
    }
    badges
}

fn page_end(offset: usize, count: usize, has_more: bool) -> (Option<usize>, bool) {
    if !has_more {
        return (None, false);
    }
    if offset >= GIT_COMMIT_OFFSET_MAX || count > GIT_COMMIT_OFFSET_MAX - offset {
        // The command layer clamps offsets to GIT_COMMIT_OFFSET_MAX. Returning
        // another offset here would make the next request repeat this page.
        return (None, true);
    }
    (Some(offset + count), false)
}

fn resolve_walk_tips(repo: &Repository, branch: Option<&str>) -> Result<Vec<Oid>, GitError> {
    let mut tips = match branch {
        None | Some("HEAD") => match repo.head() {
            Ok(head) => {
                let commit = head.peel_to_commit().map_err(map_git_error)?;
                vec![commit.id()]
            }
            Err(error) if error.code() == ErrorCode::UnbornBranch => Vec::new(),
            Err(error) => return Err(map_git_error(error)),
        },
        Some("*") => {
            let branches = repo
                .branches(Some(BranchType::Local))
                .map_err(map_git_error)?;
            let mut tips = Vec::new();
            for next in branches {
                let (branch, _) = next.map_err(map_git_error)?;
                if let Some(oid) = branch.get().target() {
                    if tips.len() >= GIT_REF_MAX {
                        return Err(GitError::InvalidArgument(format!(
                            "本地分支超过 {GIT_REF_MAX} 个，请选择单个分支后重试"
                        )));
                    }
                    tips.push(oid);
                }
            }
            tips
        }
        Some(name) => {
            let refname = format!("refs/heads/{name}");
            if !git2::Reference::is_valid_name(&refname) {
                return Err(GitError::InvalidArgument("分支名无效".into()));
            }
            let reference = repo
                .find_reference(&refname)
                .map_err(|_| GitError::NotFound(format!("分支 {name}")))?;
            let oid = reference
                .target()
                .ok_or_else(|| GitError::NotFound(format!("分支 {name}")))?;
            vec![oid]
        }
    };
    tips.sort();
    tips.dedup();
    Ok(tips)
}

#[cfg(test)]
pub(crate) fn read_commits(
    project_path: &str,
    branch: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<GitCommitList, GitError> {
    read_commits_with_snapshot(project_path, branch, offset, limit, None)
}

pub(crate) fn read_commits_with_snapshot(
    project_path: &str,
    branch: Option<&str>,
    offset: usize,
    limit: usize,
    walk_tips: Option<&[String]>,
) -> Result<GitCommitList, GitError> {
    let repo = open_repository(project_path)?;
    let limit = limit.clamp(1, GIT_COMMIT_PAGE_MAX);
    let offset = offset.min(GIT_COMMIT_OFFSET_MAX);
    let mut walk = repo.revwalk().map_err(map_git_error)?;
    walk.set_sorting(Sort::TIME).map_err(map_git_error)?;

    let branch = branch.map(str::trim).filter(|value| !value.is_empty());
    let mut tips = if let Some(raw_tips) = walk_tips {
        if raw_tips.len() > GIT_REF_MAX {
            return Err(GitError::InvalidArgument("提交分页快照无效，请刷新".into()));
        }
        raw_tips
            .iter()
            .map(|oid| {
                Oid::from_str(oid)
                    .map_err(|_| GitError::InvalidArgument("提交分页快照无效，请刷新".into()))
            })
            .collect::<Result<Vec<_>, _>>()?
    } else {
        resolve_walk_tips(&repo, branch)?
    };
    tips.sort();
    tips.dedup();
    for oid in &tips {
        walk.push(*oid).map_err(map_git_error)?;
    }

    let badges = collect_ref_badges(&repo);
    let mut commits = Vec::new();
    let mut index = 0usize;
    let mut has_more = false;
    for next in walk {
        let oid = next.map_err(map_git_error)?;
        if index < offset {
            index += 1;
            continue;
        }
        if commits.len() >= limit {
            has_more = true;
            break;
        }
        let commit = repo.find_commit(oid).map_err(map_git_error)?;
        commits.push(summarize_commit(&commit, &badges));
        index += 1;
    }
    let (next_offset, history_truncated) = page_end(offset, commits.len(), has_more);
    Ok(GitCommitList {
        commits,
        next_offset,
        history_truncated,
        walk_tips: tips.into_iter().map(|oid| oid.to_string()).collect(),
    })
}

fn file_change(delta: &git2::DiffDelta<'_>) -> GitFileChange {
    let status = match delta.status() {
        Delta::Added | Delta::Untracked => "added",
        Delta::Deleted => "deleted",
        Delta::Modified => "modified",
        Delta::Renamed => "renamed",
        Delta::Copied => "copied",
        Delta::Typechange => "typechange",
        _ => "changed",
    }
    .to_string();
    let new_path = delta.new_file().path();
    let old_path = delta.old_file().path();
    let path = new_path.or(old_path).map(display_path).unwrap_or_default();
    let old_path = if matches!(delta.status(), Delta::Renamed | Delta::Copied) {
        old_path
            .filter(|old| Some(*old) != new_path)
            .map(display_path)
    } else {
        None
    };
    GitFileChange {
        path: sanitize_text(&path, GIT_TEXT_FIELD_MAX_BYTES),
        old_path: old_path.map(|path| sanitize_text(&path, GIT_TEXT_FIELD_MAX_BYTES)),
        status,
    }
}

pub(crate) fn read_commit_detail(
    project_path: &str,
    oid: &str,
) -> Result<GitCommitDetail, GitError> {
    let repo = open_repository(project_path)?;
    let oid_text = oid.trim();
    let oid =
        Oid::from_str(oid_text).map_err(|_| GitError::InvalidArgument("提交 ID 无效".into()))?;
    let commit = repo
        .find_commit(oid)
        .map_err(|_| GitError::NotFound(format!("提交 {oid_text}")))?;
    let tree = commit.tree().map_err(map_git_error)?;
    let parent_tree = if commit.parent_count() > 0 {
        Some(
            commit
                .parent(0)
                .map_err(map_git_error)?
                .tree()
                .map_err(map_git_error)?,
        )
    } else {
        None
    };
    let mut diff = repo
        .diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)
        .map_err(map_git_error)?;
    // libgit2 only emits Renamed/Copied deltas after similarity detection. Without
    // this a pure `git mv` is reported as a separate deletion plus addition, and the
    // renamed/copied display path below is unreachable for real commits.
    diff.find_similar(None).map_err(map_git_error)?;
    let mut files = Vec::new();
    let mut total = 0usize;
    for delta in diff.deltas() {
        total += 1;
        if files.len() >= GIT_COMMIT_FILE_MAX {
            continue;
        }
        files.push(file_change(&delta));
    }
    let full_oid = commit.id().to_string();
    let author = commit.author();
    let committer = commit.committer();
    let summary = commit
        .summary()
        .ok()
        .flatten()
        .map(|summary| sanitize_text(summary, 200))
        .filter(|summary| !summary.is_empty())
        .unwrap_or_else(|| fallback_summary(&commit));
    Ok(GitCommitDetail {
        short_oid: short_oid(&full_oid),
        oid: full_oid.clone(),
        summary,
        message: sanitize_text(
            &String::from_utf8_lossy(commit.message_bytes()),
            GIT_COMMIT_MESSAGE_MAX_BYTES,
        ),
        author_name: sanitize_text(&String::from_utf8_lossy(author.name_bytes()), 120),
        authored_at: author.when().seconds(),
        committed_at: committer.when().seconds(),
        parents: commit
            .parent_ids()
            .map(|parent| parent.to_string())
            .collect(),
        files,
        files_truncated: total > GIT_COMMIT_FILE_MAX,
        github_commit_url: pick_unique_github_remote(&repo)
            .map(|github| format!("{}/commit/{full_oid}", github.web_url)),
    })
}

pub(crate) fn read_refs(project_path: &str) -> Result<GitRefs, GitError> {
    let repo = open_repository(project_path)?;
    let mut branches = Vec::new();
    let mut truncated = false;
    let mut all = repo
        .branches(Some(BranchType::Local))
        .map_err(map_git_error)?;
    for next in all.by_ref() {
        let (branch, _) = next.map_err(map_git_error)?;
        if branches.len() >= GIT_REF_MAX {
            truncated = true;
            break;
        }
        let Some(oid) = branch.get().target() else {
            continue;
        };
        let oid_text = oid.to_string();
        let raw_name = branch.name_bytes().map_err(map_git_error)?;
        let selectable = std::str::from_utf8(raw_name).is_ok();
        let name = String::from_utf8_lossy(raw_name).to_string();
        let committed_at = repo
            .find_commit(oid)
            .ok()
            .map(|commit| commit.time().seconds());
        branches.push(GitBranchRef {
            name,
            selectable,
            short_oid: short_oid(&oid_text),
            oid: oid_text,
            is_head: branch.is_head(),
            committed_at,
        });
    }
    branches.sort_by(|left, right| {
        right
            .is_head
            .cmp(&left.is_head)
            .then_with(|| left.name.cmp(&right.name))
    });

    let tag_refs = repo.references_glob("refs/tags/*").map_err(map_git_error)?;
    let mut tags = Vec::new();
    for next in tag_refs {
        if tags.len() >= GIT_REF_MAX {
            truncated = true;
            break;
        }
        let reference = next.map_err(map_git_error)?;
        let Ok(full_name) = reference.name() else {
            truncated = true;
            continue;
        };
        let name = full_name.strip_prefix("refs/tags/").unwrap_or(full_name);
        let target = reference
            .peel_to_commit()
            .ok()
            .map(|commit| commit.id())
            .or_else(|| reference.target());
        let (oid, short) = match target {
            Some(oid) => {
                let text = oid.to_string();
                let short = short_oid(&text);
                (Some(text), Some(short))
            }
            None => (None, None),
        };
        tags.push(GitTagRef {
            name: name.to_string(),
            oid,
            short_oid: short,
        });
    }

    Ok(GitRefs {
        branches,
        tags,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use git2::{Signature, Time};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "csm-git-engine-{label}-{}-{}",
                std::process::id(),
                NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn text(&self) -> String {
            self.0.to_string_lossy().to_string()
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn init_repo(label: &str) -> (TestDir, Repository) {
        let directory = TestDir::new(label);
        let repo = Repository::init(directory.path()).unwrap();
        (directory, repo)
    }

    fn signature(seconds: i64) -> Signature<'static> {
        Signature::new("Test User", "test@example.com", &Time::new(seconds, 0)).unwrap()
    }

    fn commit_file(
        repo: &Repository,
        file: &str,
        contents: &str,
        message: &str,
        seconds: i64,
    ) -> Oid {
        let path = repo.workdir().unwrap().join(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, contents).unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new(file)).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let parents: Vec<Commit<'_>> = repo
            .head()
            .ok()
            .and_then(|head| head.peel_to_commit().ok())
            .into_iter()
            .collect();
        let parent_refs: Vec<&Commit<'_>> = parents.iter().collect();
        let author = signature(seconds);
        repo.commit(Some("HEAD"), &author, &author, message, &tree, &parent_refs)
            .unwrap()
    }

    fn set_origin(repo: &Repository, url: &str) {
        repo.remote("origin", url).unwrap();
    }

    fn append_config(repo: &Repository, contents: &[u8]) {
        let mut config = std::fs::OpenOptions::new()
            .append(true)
            .open(repo.path().join("config"))
            .unwrap();
        std::io::Write::write_all(&mut config, contents).unwrap();
    }

    #[cfg(unix)]
    fn point_head_at_raw_branch(repo: &Repository, branch: &[u8], oid: Option<Oid>) {
        if let Some(oid) = oid {
            // Packed refs carry a non-UTF-8 branch name without depending on
            // whether the filesystem accepts that name as a loose-ref filename.
            let mut packed = b"# pack-refs with: peeled fully-peeled sorted \n".to_vec();
            packed.extend_from_slice(format!("{oid} refs/heads/").as_bytes());
            packed.extend_from_slice(branch);
            packed.push(b'\n');
            std::fs::write(repo.path().join("packed-refs"), packed).unwrap();
        }
        let mut head = b"ref: refs/heads/".to_vec();
        head.extend_from_slice(branch);
        head.push(b'\n');
        std::fs::write(repo.path().join("HEAD"), head).unwrap();
    }

    #[cfg(unix)]
    fn append_raw_branch_config(repo: &Repository, branch: &[u8], key: &str, value: &str) {
        let mut raw = b"[branch \"".to_vec();
        raw.extend_from_slice(branch);
        raw.extend_from_slice(b"\"]\n\t");
        raw.extend_from_slice(key.as_bytes());
        raw.extend_from_slice(b" = ");
        raw.extend_from_slice(value.as_bytes());
        raw.push(b'\n');
        append_config(repo, &raw);
    }

    #[test]
    fn reports_unborn_repository_without_error() {
        let (directory, _repo) = init_repo("unborn");
        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(summary.head.state, "unborn");
        assert!(summary.head.oid.is_none());
        assert!(summary.head.branch.is_some());
        assert!(!summary.is_bare);

        let commits = read_commits(&directory.text(), None, 0, 10).unwrap();
        assert!(commits.commits.is_empty());
        assert!(commits.next_offset.is_none());
    }

    #[test]
    fn reports_head_commit_and_github_remote() {
        let (directory, repo) = init_repo("summary");
        commit_file(&repo, "a.txt", "hello", "first commit", 1_700_000_000);
        set_origin(&repo, "git@github.com:owner/repo.git");

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(summary.head.state, "branch");
        assert!(summary.head.oid.is_some());
        assert_eq!(summary.head.summary.as_deref(), Some("first commit"));
        assert_eq!(summary.head.committed_at, Some(1_700_000_000));
        assert_eq!(summary.github_association, "unique");
        let github = summary.github.unwrap();
        assert_eq!(github.owner, "owner");
        assert_eq!(github.repo, "repo");
        assert_eq!(github.web_url, "https://github.com/owner/repo");
    }

    #[test]
    fn summary_handles_detached_head() {
        let (directory, repo) = init_repo("detached");
        let first = commit_file(&repo, "a.txt", "one", "first", 1_700_000_000);
        commit_file(&repo, "a.txt", "two", "second", 1_700_000_100);
        repo.set_head_detached(first).unwrap();

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(summary.head.state, "detached");
        assert_eq!(summary.head.branch, None);
        assert_eq!(
            summary.head.oid.as_deref(),
            Some(first.to_string().as_str())
        );
    }

    #[test]
    fn discovery_does_not_cross_a_home_ceiling() {
        let directory = TestDir::new("ceiling");
        let _repo = Repository::init(directory.path()).unwrap();
        let child = directory.path().join("child");
        std::fs::create_dir_all(&child).unwrap();

        let error = open_repository_with_ceiling(&child.to_string_lossy(), Some(directory.path()))
            .err()
            .unwrap();
        assert_eq!(error, GitError::NotRepository);

        let opened =
            open_repository_with_ceiling(&directory.text(), Some(directory.path())).unwrap();
        assert!(opened.workdir().is_some());
    }

    #[test]
    fn exact_home_never_inherits_an_ancestor_repository() {
        let directory = TestDir::new("exact-home-ceiling");
        let _parent_repo = Repository::init(directory.path()).unwrap();
        let home = directory.path().join("home");
        std::fs::create_dir_all(&home).unwrap();

        let error = open_repository_with_ceiling(&home.to_string_lossy(), Some(&home))
            .err()
            .unwrap();
        assert_eq!(error, GitError::NotRepository);

        let _home_repo = Repository::init(&home).unwrap();
        let opened = open_repository_with_ceiling(&home.to_string_lossy(), Some(&home)).unwrap();
        assert_eq!(
            std::fs::canonicalize(opened.workdir().unwrap()).unwrap(),
            std::fs::canonicalize(&home).unwrap()
        );
    }

    #[cfg(windows)]
    #[test]
    fn display_path_preserves_windows_drive_roots() {
        assert_eq!(display_path(Path::new(r"C:\")), r"C:\");
        assert_eq!(display_path(Path::new(r"\\?\C:\")), r"C:\");
        assert_eq!(display_path(Path::new(r"C:\repo\")), r"C:\repo");
    }

    #[test]
    fn rejects_missing_or_invalid_project_paths() {
        let missing = std::env::temp_dir().join("csm-git-engine-does-not-exist-20261130");
        assert_eq!(
            read_summary(&missing.to_string_lossy()).err().unwrap(),
            GitError::InvalidProjectPath
        );

        let directory = TestDir::new("file-path");
        let file = directory.path().join("plain.txt");
        std::fs::write(&file, "not a directory").unwrap();
        assert_eq!(
            read_summary(&file.to_string_lossy()).err().unwrap(),
            GitError::InvalidProjectPath
        );
    }

    #[test]
    fn overview_counts_staged_unstaged_untracked_and_ignored() {
        let (directory, repo) = init_repo("status");
        commit_file(&repo, "tracked.txt", "one", "first", 1_700_000_000);
        std::fs::write(directory.path().join(".gitignore"), "ignored.txt\n").unwrap();
        std::fs::write(directory.path().join("ignored.txt"), "ignored").unwrap();
        std::fs::write(directory.path().join("tracked.txt"), "changed").unwrap();
        std::fs::write(directory.path().join("untracked.txt"), "new").unwrap();
        std::fs::write(directory.path().join("staged.txt"), "staged").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("staged.txt")).unwrap();
        index.write().unwrap();

        let overview = read_overview(&directory.text()).unwrap();
        let status = overview.status.unwrap();
        assert_eq!(status.staged, 1);
        assert_eq!(status.unstaged, 1);
        assert_eq!(status.untracked, 2); // .gitignore and untracked.txt
        assert_eq!(status.conflicted, 0);
        assert_eq!(overview.state, "clean");
        assert_eq!(overview.stash_count, Some(0));
    }

    #[test]
    fn overview_counts_a_staged_rename_as_one_staged_change() {
        let (directory, repo) = init_repo("status-staged-rename");
        commit_file(
            &repo,
            "old.js",
            "identical content long enough for rename similarity detection",
            "first",
            1_700_000_000,
        );
        // Stage a pure rename: move on disk, then drop the old path and add the new one.
        std::fs::rename(
            directory.path().join("old.js"),
            directory.path().join("new.js"),
        )
        .unwrap();
        let mut index = repo.index().unwrap();
        index.remove_path(Path::new("old.js")).unwrap();
        index.add_path(Path::new("new.js")).unwrap();
        index.write().unwrap();

        let overview = read_overview(&directory.text()).unwrap();
        let status = overview.status.unwrap();
        assert_eq!(
            status.staged, 1,
            "a pure staged rename is one change, not delete+add"
        );
        assert_eq!(status.unstaged, 0);
        assert_eq!(status.untracked, 0);
    }

    #[test]
    fn overview_counts_a_workdir_rename_as_unstaged_not_untracked() {
        let (directory, repo) = init_repo("status-workdir-rename");
        commit_file(
            &repo,
            "old.js",
            "identical content long enough for rename similarity detection",
            "first",
            1_700_000_000,
        );
        // Rename only on disk; leave it unstaged.
        std::fs::rename(
            directory.path().join("old.js"),
            directory.path().join("new.js"),
        )
        .unwrap();

        let overview = read_overview(&directory.text()).unwrap();
        let status = overview.status.unwrap();
        assert_eq!(
            status.unstaged, 1,
            "the renamed tracked file is one unstaged change"
        );
        assert_eq!(
            status.untracked, 0,
            "the renamed tracked file is not untracked"
        );
    }

    #[test]
    fn an_unreadable_status_does_not_hide_the_rest_of_the_overview() {
        let (directory, repo) = init_repo("status-degraded");
        commit_file(&repo, "tracked.txt", "one", "first", 1_700_000_000);
        drop(repo);
        std::fs::write(directory.path().join(".git/index"), b"not a Git index").unwrap();

        let overview = read_overview(&directory.text()).unwrap();
        assert!(overview.status.is_none());
        assert!(overview.status_error.is_some());
        assert_eq!(overview.summary.head.summary.as_deref(), Some("first"));
        assert_eq!(
            read_commits(&directory.text(), None, 0, 10)
                .unwrap()
                .commits
                .len(),
            1
        );
    }

    #[test]
    fn commits_are_newest_first_and_paginate() {
        let (directory, repo) = init_repo("commits");
        let first = commit_file(&repo, "a.txt", "1", "one", 1_700_000_000);
        let second = commit_file(&repo, "a.txt", "2", "two", 1_700_000_100);
        let third = commit_file(&repo, "a.txt", "3", "three", 1_700_000_200);

        let page = read_commits(&directory.text(), None, 0, 2).unwrap();
        assert_eq!(page.commits.len(), 2);
        assert_eq!(page.commits[0].oid, third.to_string());
        assert_eq!(page.commits[1].oid, second.to_string());
        assert_eq!(page.next_offset, Some(2));

        let page = read_commits(&directory.text(), None, 2, 2).unwrap();
        assert_eq!(page.commits.len(), 1);
        assert_eq!(page.commits[0].oid, first.to_string());
        assert_eq!(page.next_offset, None);
    }

    #[test]
    fn commit_list_reads_all_branches_and_badges() {
        let (directory, repo) = init_repo("all-branches");
        let base = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let base_commit = repo.find_commit(base).unwrap();
        repo.branch("feature", &base_commit, false).unwrap();
        repo.set_head("refs/heads/feature").unwrap();
        commit_file(&repo, "b.txt", "two", "feature commit", 1_700_000_100);
        repo.set_head("refs/heads/master").unwrap();

        repo.tag_lightweight("v1", base_commit.as_object(), false)
            .unwrap();
        let page = read_commits(&directory.text(), Some("*"), 0, 10).unwrap();
        assert_eq!(page.commits.len(), 2);
        assert!(page
            .commits
            .iter()
            .any(|commit| commit.refs.iter().any(|label| label == "feature")));
        assert!(page
            .commits
            .iter()
            .any(|commit| commit.refs.iter().any(|label| label == "tag:v1")));
        assert_eq!(page.commits[0].summary, "feature commit");
    }

    #[test]
    fn commit_detail_shows_root_and_followup_changes() {
        let (directory, repo) = init_repo("detail");
        let first = commit_file(&repo, "a.txt", "one", "first", 1_700_000_000);
        let second = commit_file(&repo, "a.txt", "two", "second\n\nbody", 1_700_000_100);
        set_origin(&repo, "https://github.com/owner/repo.git");

        let detail = read_commit_detail(&directory.text(), &first.to_string()).unwrap();
        assert!(detail.parents.is_empty());
        assert_eq!(detail.files.len(), 1);
        assert_eq!(detail.files[0].path, "a.txt");
        assert_eq!(detail.files[0].status, "added");

        let detail = read_commit_detail(&directory.text(), &second.to_string()).unwrap();
        assert_eq!(detail.parents, vec![first.to_string()]);
        assert!(detail.message.contains("second"));
        assert!(detail.message.contains("body"));
        assert_eq!(detail.files[0].status, "modified");
        assert_eq!(
            detail.github_commit_url.as_deref(),
            Some(format!("https://github.com/owner/repo/commit/{second}").as_str())
        );
    }

    #[test]
    fn commit_detail_detects_pure_rename() {
        let (directory, repo) = init_repo("detail-rename");
        let first = commit_file(
            &repo,
            "old.js",
            "identical content\n",
            "first",
            1_700_000_000,
        );
        // Pure rename: identical content moved to a new path, no other change.
        let workdir = repo.workdir().unwrap().to_path_buf();
        std::fs::rename(workdir.join("old.js"), workdir.join("new.js")).unwrap();
        let mut index = repo.index().unwrap();
        index.remove_path(Path::new("old.js")).unwrap();
        index.add_path(Path::new("new.js")).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let parent = repo.find_commit(first).unwrap();
        let author = signature(1_700_000_100);
        let second = repo
            .commit(Some("HEAD"), &author, &author, "rename", &tree, &[&parent])
            .unwrap();

        let detail = read_commit_detail(&directory.text(), &second.to_string()).unwrap();
        assert_eq!(detail.files.len(), 1);
        assert_eq!(detail.files[0].status, "renamed");
        assert_eq!(detail.files[0].path, "new.js");
        assert_eq!(detail.files[0].old_path.as_deref(), Some("old.js"));
    }

    #[test]
    fn commit_detail_rejects_bad_oids() {
        let (directory, _repo) = init_repo("bad-oid");
        assert!(matches!(
            read_commit_detail(&directory.text(), "not-an-oid"),
            Err(GitError::InvalidArgument(_))
        ));
        let missing = "0123456789abcdef0123456789abcdef01234567";
        assert!(matches!(
            read_commit_detail(&directory.text(), missing),
            Err(GitError::NotFound(_))
        ));
    }

    #[test]
    fn refs_lists_local_branches_and_tags() {
        let (directory, repo) = init_repo("refs");
        let base = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let base_commit = repo.find_commit(base).unwrap();
        repo.branch("feature", &base_commit, false).unwrap();
        repo.tag_lightweight("v1", base_commit.as_object(), false)
            .unwrap();
        repo.tag_lightweight("release/v2", base_commit.as_object(), false)
            .unwrap();

        let refs = read_refs(&directory.text()).unwrap();
        assert_eq!(refs.branches.len(), 2);
        assert!(refs.branches[0].is_head);
        assert!(refs.branches.iter().any(|branch| branch.name == "feature"));
        assert!(refs.tags.iter().any(|tag| tag.name == "v1"));
        assert!(refs.tags.iter().any(|tag| tag.name == "release/v2"));
        assert!(!refs.truncated);
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_branch_is_disclosed_without_aliasing_a_real_replacement_character_branch() {
        let (directory, repo) = init_repo("non-utf8-branch-ref");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let commit = repo.find_commit(oid).unwrap();
        repo.branch("topic-\u{fffd}", &commit, false).unwrap();
        let mut packed = b"# pack-refs with: peeled fully-peeled sorted \n".to_vec();
        packed.extend_from_slice(format!("{oid} refs/heads/topic-").as_bytes());
        packed.push(0xff);
        packed.push(b'\n');
        std::fs::write(repo.path().join("packed-refs"), packed).unwrap();

        let refs = read_refs(&directory.text()).unwrap();
        let matching: Vec<_> = refs
            .branches
            .iter()
            .filter(|branch| branch.name == "topic-\u{fffd}")
            .collect();
        assert_eq!(matching.len(), 2);
        assert_eq!(
            matching.iter().filter(|branch| branch.selectable).count(),
            1
        );
        assert_eq!(
            matching.iter().filter(|branch| !branch.selectable).count(),
            1
        );
        assert_eq!(
            read_commits(&directory.text(), Some("topic-\u{fffd}"), 0, 10)
                .unwrap()
                .commits
                .len(),
            1,
            "the real UTF-8 replacement-character branch remains independently selectable"
        );
    }

    #[test]
    fn reference_reads_and_all_branch_walks_have_hard_processing_caps() {
        let (directory, repo) = init_repo("reference-caps");
        let base = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let base_commit = repo.find_commit(base).unwrap();
        for index in 0..=GIT_REF_MAX {
            repo.branch(&format!("bulk-{index:04}"), &base_commit, false)
                .unwrap();
            repo.tag_lightweight(&format!("bulk-{index:04}"), base_commit.as_object(), false)
                .unwrap();
        }

        let refs = read_refs(&directory.text()).unwrap();
        assert_eq!(refs.branches.len(), GIT_REF_MAX);
        assert_eq!(refs.tags.len(), GIT_REF_MAX);
        assert!(refs.truncated);

        let head_page = read_commits(&directory.text(), None, 0, 1).unwrap();
        assert_eq!(head_page.commits.len(), 1);
        let error = read_commits(&directory.text(), Some("*"), 0, 30)
            .err()
            .unwrap();
        assert!(error.to_string().contains("请选择单个分支"));
    }

    #[test]
    fn invalid_branch_name_is_rejected() {
        let (directory, _repo) = init_repo("bad-branch");
        assert!(matches!(
            read_commits(&directory.text(), Some("bad..name"), 0, 10),
            Err(GitError::InvalidArgument(_))
        ));
        assert!(matches!(
            read_commits(&directory.text(), Some("missing"), 0, 10),
            Err(GitError::NotFound(_))
        ));
    }

    #[test]
    fn bare_repository_skips_status() {
        let directory = TestDir::new("bare");
        let repo = Repository::init_bare(directory.path()).unwrap();
        let signature = signature(1_700_000_000);
        // A bare repository cannot stage a worktree path, but it can commit
        // an empty tree built directly from the object database.
        let builder = repo.treebuilder(None).unwrap();
        let tree_id = builder.write().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &signature, &signature, "bare", &tree, &[])
            .unwrap();

        let summary = read_summary(&directory.text()).unwrap();
        assert!(summary.is_bare);
        let overview = read_overview(&directory.text()).unwrap();
        assert!(overview.status.is_none());
    }

    #[test]
    fn discovery_from_nested_directory_resolves_repository_root() {
        let (directory, repo) = init_repo("nested");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let nested = directory.path().join("one").join("two");
        std::fs::create_dir_all(&nested).unwrap();

        let summary = read_summary(&nested.to_string_lossy()).unwrap();
        assert_eq!(
            std::fs::canonicalize(&summary.repo_root).unwrap(),
            std::fs::canonicalize(directory.path()).unwrap()
        );
    }

    #[test]
    fn finds_nested_repositories_within_three_levels() {
        let directory = TestDir::new("nested-find");
        let workspace = directory.path().join("workspace");
        std::fs::create_dir_all(&workspace).unwrap();
        Repository::init(workspace.join("alpha")).unwrap();
        let beta = Repository::init(workspace.join("beta")).unwrap();
        let beta_oid = commit_file(&beta, "a.txt", "one", "base", 1_700_000_000);
        std::fs::create_dir_all(workspace.join("plain")).unwrap();
        Repository::init(workspace.join(".hidden")).unwrap();
        let deeper = workspace.join("group").join("inner");
        std::fs::create_dir_all(deeper.parent().unwrap()).unwrap();
        Repository::init(deeper).unwrap();
        let too_deep = workspace.join("one").join("two").join("three").join("four");
        std::fs::create_dir_all(too_deep.parent().unwrap()).unwrap();
        Repository::init(too_deep).unwrap();

        let search = find_nested_repositories(&workspace.to_string_lossy()).unwrap();
        assert!(!search.truncated);
        let found = search.candidates;
        assert_eq!(
            found
                .iter()
                .map(|candidate| candidate.name.as_str())
                .collect::<Vec<_>>(),
            vec!["alpha", "beta", "inner"]
        );
        assert!(found
            .iter()
            .all(|candidate| candidate.path.ends_with(&candidate.name)));

        let alpha = found
            .iter()
            .find(|candidate| candidate.name == "alpha")
            .unwrap();
        assert!(!alpha.has_commits);
        assert!(alpha.short_oid.is_none());
        let beta = found
            .iter()
            .find(|candidate| candidate.name == "beta")
            .unwrap();
        assert!(beta.has_commits);
        assert!(beta.branch.is_some());
        let beta_oid_text = beta_oid.to_string();
        assert_eq!(beta.short_oid.as_deref(), Some(&beta_oid_text[..8]));
        assert!(found.iter().all(|candidate| candidate.name != "three"));
    }

    #[test]
    fn an_unborn_head_does_not_hide_commits_on_other_branches() {
        let root = TestDir::new("unborn-with-branches");
        let workspace = root.path().join("workspace");
        let nested = workspace.join("nested");
        std::fs::create_dir_all(&workspace).unwrap();
        let repo = Repository::init(&nested).unwrap();
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let commit = repo.find_commit(oid).unwrap();
        repo.branch("feature", &commit, false).unwrap();
        repo.set_head("refs/heads/empty-current-branch").unwrap();
        assert_eq!(read_head(&repo).unwrap().state, "unborn");

        let search = find_nested_repositories(&workspace.to_string_lossy()).unwrap();
        assert!(!search.truncated);
        let found = search.candidates;
        assert_eq!(found.len(), 1);
        assert!(found[0].has_commits);
        assert_eq!(found[0].branch.as_deref(), Some("feature"));
        let oid_text = oid.to_string();
        assert_eq!(found[0].short_oid.as_deref(), Some(&oid_text[..8]));

        let all = read_commits(&nested.to_string_lossy(), Some("*"), 0, 10).unwrap();
        assert_eq!(all.commits.len(), 1);
        assert_eq!(all.commits[0].oid, oid_text);
    }

    #[test]
    fn pagination_never_repeats_a_clamped_offset() {
        assert_eq!(page_end(0, 30, true), (Some(30), false));
        assert_eq!(page_end(30, 30, false), (None, false));
        assert_eq!(page_end(GIT_COMMIT_OFFSET_MAX, 30, true), (None, true));
        assert_eq!(page_end(GIT_COMMIT_OFFSET_MAX - 5, 30, true), (None, true));
    }

    #[test]
    fn a_repository_project_reports_no_nested_candidates() {
        let (directory, _repo) = init_repo("nested-root");
        assert!(find_nested_repositories(&directory.text())
            .unwrap()
            .candidates
            .is_empty());
    }

    #[test]
    fn finds_a_direct_child_linked_worktree() {
        let root = TestDir::new("nested-worktree");
        let main = root.path().join("main");
        std::fs::create_dir_all(&main).unwrap();
        let repo = Repository::init(&main).unwrap();
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let workspace = root.path().join("workspace");
        std::fs::create_dir_all(&workspace).unwrap();
        let linked = workspace.join("linked");
        drop(repo.worktree("linked", &linked, None).unwrap());

        let search = find_nested_repositories(&workspace.to_string_lossy()).unwrap();
        assert!(!search.truncated);
        let found = search.candidates;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "linked");
        assert!(found[0].has_commits);
        assert!(found[0].branch.is_some());
        assert!(found[0].short_oid.is_some());
        assert!(linked.join(".git").is_file());
    }

    #[test]
    fn nested_repository_candidate_limit_is_reported_as_truncated() {
        let root = TestDir::new("nested-truncated");
        let workspace = root.path().join("workspace");
        std::fs::create_dir_all(&workspace).unwrap();
        for index in 0..=NESTED_REPOSITORY_MAX {
            Repository::init(workspace.join(format!("repo-{index:02}"))).unwrap();
        }

        let search = find_nested_repositories(&workspace.to_string_lossy()).unwrap();
        assert_eq!(search.candidates.len(), NESTED_REPOSITORY_MAX);
        assert!(search.truncated);
    }

    #[test]
    fn overview_reports_stash_count() {
        let (directory, mut repo) = init_repo("stash");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        std::fs::write(directory.path().join("a.txt"), "modified").unwrap();
        let stasher = signature(1_700_000_100);
        repo.stash_save(&stasher, "work in progress", None).unwrap();

        let overview = read_overview(&directory.text()).unwrap();
        assert_eq!(overview.stash_count, Some(1));
        assert_eq!(overview.status.unwrap().unstaged, 0);
    }

    #[test]
    fn overview_reports_ahead_of_local_upstream() {
        let (directory, repo) = init_repo("upstream");
        let base = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let base_commit = repo.find_commit(base).unwrap();
        repo.branch("upstream", &base_commit, false).unwrap();
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        {
            let mut config = repo.config().unwrap();
            config
                .set_str(&format!("branch.{branch_name}.remote"), ".")
                .unwrap();
            config
                .set_str(
                    &format!("branch.{branch_name}.merge"),
                    "refs/heads/upstream",
                )
                .unwrap();
        }
        commit_file(&repo, "a.txt", "two", "local only", 1_700_000_100);

        let overview = read_overview(&directory.text()).unwrap();
        let upstream = overview.upstream.unwrap();
        assert_eq!(upstream.name, "upstream");
        assert_eq!(upstream.ahead, 1);
        assert_eq!(upstream.behind, 0);
    }

    #[test]
    fn several_github_remotes_are_not_guessed_from_origin() {
        let (directory, repo) = init_repo("ambiguous-remotes");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        repo.remote("upstream", "https://github.com/other/repo.git")
            .unwrap();
        repo.remote("origin", "https://github.com/owner/repo.git")
            .unwrap();

        let summary = read_summary(&directory.text()).unwrap();
        assert!(summary.github.is_none());
        assert_eq!(summary.github_association, "unresolved");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert!(detail.github_commit_url.is_none());
    }

    #[test]
    fn current_branch_tracking_remote_selects_the_associated_github_repo() {
        let (directory, repo) = init_repo("tracking-remote");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        repo.remote("origin", "https://github.com/owner/repo.git")
            .unwrap();
        repo.remote("wiselinking", "https://github.com/other/repo.git")
            .unwrap();
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.remote"), "wiselinking")
            .unwrap();

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(
            summary.github.map(|github| github.web_url),
            Some("https://github.com/other/repo".into())
        );
        assert_eq!(summary.github_association, "explicit");
    }

    #[test]
    fn branch_push_remote_precedes_tracking_and_global_default_remotes() {
        let (directory, repo) = init_repo("branch-push-remote");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        repo.remote("origin", "https://github.com/owner/repo.git")
            .unwrap();
        repo.remote("wiselinking", "https://github.com/other/repo.git")
            .unwrap();
        repo.remote("default", "https://github.com/default/repo.git")
            .unwrap();
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        let mut config = repo.config().unwrap();
        config
            .set_str(&format!("branch.{branch_name}.remote"), "origin")
            .unwrap();
        config.set_str("remote.pushDefault", "default").unwrap();
        config
            .set_str(&format!("branch.{branch_name}.pushRemote"), "wiselinking")
            .unwrap();
        drop(config);

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(
            summary.github.map(|github| github.web_url),
            Some("https://github.com/other/repo".into())
        );
    }

    #[test]
    fn remote_push_default_precedes_the_tracking_remote() {
        let (directory, repo) = init_repo("default-push-remote");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        repo.remote("origin", "https://github.com/owner/repo.git")
            .unwrap();
        repo.remote("wiselinking", "https://github.com/other/repo.git")
            .unwrap();
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        let mut config = repo.config().unwrap();
        config
            .set_str(&format!("branch.{branch_name}.remote"), "origin")
            .unwrap();
        config.set_str("remote.pushDefault", "wiselinking").unwrap();
        drop(config);

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(
            summary.github.map(|github| github.web_url),
            Some("https://github.com/other/repo".into())
        );
    }

    #[test]
    fn unreadable_branch_push_remote_never_falls_back_to_other_remotes() {
        let (directory, repo) = init_repo("invalid-branch-push-remote");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/repo.git");
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        {
            let mut config = repo.config().unwrap();
            config
                .set_str(&format!("branch.{branch_name}.remote"), "origin")
                .unwrap();
            config.set_str("remote.pushDefault", "origin").unwrap();
        }
        let mut raw = format!("[branch \"{branch_name}\"]\n\tpushRemote = ").into_bytes();
        raw.extend_from_slice(b"\xff\n");
        append_config(&repo, &raw);

        let summary = read_summary(&directory.text()).unwrap();
        assert!(summary.github.is_none());
        assert_eq!(summary.github_association, "unreadable");
    }

    #[test]
    fn unreadable_global_push_default_never_falls_back_to_tracking() {
        let (directory, repo) = init_repo("invalid-global-push-default");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/repo.git");
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.remote"), "origin")
            .unwrap();
        append_config(&repo, b"[remote]\n\tpushDefault = \xff\n");

        let summary = read_summary(&directory.text()).unwrap();
        assert!(summary.github.is_none());
        assert_eq!(summary.github_association, "unreadable");
    }

    #[test]
    fn unreadable_tracking_remote_never_falls_back_to_unique_github() {
        let (directory, repo) = init_repo("invalid-tracking-remote");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/repo.git");
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        let mut raw = format!("[branch \"{branch_name}\"]\n\tremote = ").into_bytes();
        raw.extend_from_slice(b"\xff\n");
        append_config(&repo, &raw);

        let summary = read_summary(&directory.text()).unwrap();
        assert!(summary.github.is_none());
        assert_eq!(summary.github_association, "unreadable");
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_head_preserves_branch_push_remote_priority() {
        for born in [false, true] {
            let label = if born {
                "raw-head-born"
            } else {
                "raw-head-unborn"
            };
            let (directory, repo) = init_repo(label);
            let oid = born.then(|| commit_file(&repo, "a.txt", "one", "base", 1_700_000_000));
            for (name, slug) in [
                ("branch-push", "branch-owner/branch-repo"),
                ("global-push", "global-owner/global-repo"),
                ("tracking", "tracking-owner/tracking-repo"),
            ] {
                repo.remote(name, &format!("https://github.com/{slug}.git"))
                    .unwrap();
            }
            append_raw_branch_config(&repo, b"topic-\xff", "pushRemote", "branch-push");
            append_raw_branch_config(&repo, b"topic-\xff", "remote", "tracking");
            repo.config()
                .unwrap()
                .set_str("remote.pushDefault", "global-push")
                .unwrap();
            point_head_at_raw_branch(&repo, b"topic-\xff", oid);

            let summary = read_summary(&directory.text()).unwrap();
            assert_eq!(
                summary.github.map(|github| github.web_url),
                Some("https://github.com/branch-owner/branch-repo".into()),
                "born={born}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_tracking_remote_never_falls_back_to_unique_github() {
        for born in [false, true] {
            let label = if born {
                "raw-tracking-born"
            } else {
                "raw-tracking-unborn"
            };
            let (directory, repo) = init_repo(label);
            let oid = born.then(|| commit_file(&repo, "a.txt", "one", "base", 1_700_000_000));
            repo.remote("origin", "https://github.com/guess-owner/guess-repo.git")
                .unwrap();
            repo.remote("actual", "https://example.invalid/actual/repo.git")
                .unwrap();
            append_raw_branch_config(&repo, b"topic-\xff", "remote", "actual");
            point_head_at_raw_branch(&repo, b"topic-\xff", oid);

            let summary = read_summary(&directory.text()).unwrap();
            assert!(summary.github.is_none(), "born={born}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_head_still_honors_an_unopposed_global_push_default() {
        let (directory, repo) = init_repo("raw-head-global-only");
        repo.remote(
            "global-push",
            "https://github.com/global-owner/global-repo.git",
        )
        .unwrap();
        repo.config()
            .unwrap()
            .set_str("remote.pushDefault", "global-push")
            .unwrap();
        point_head_at_raw_branch(&repo, b"topic-\xff", None);

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(
            summary.github.map(|github| github.web_url),
            Some("https://github.com/global-owner/global-repo".into())
        );
    }

    #[test]
    fn explicitly_selected_remote_uses_its_push_url() {
        let (directory, repo) = init_repo("explicit-push-url");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        repo.remote("origin", "https://github.com/old-owner/old-repo.git")
            .unwrap();
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(
                "remote.origin.pushurl",
                "git@github.com:new-owner/new-repo.git",
            )
            .unwrap();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.pushRemote"), "origin")
            .unwrap();

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(
            summary.github.map(|github| github.web_url),
            Some("https://github.com/new-owner/new-repo".into())
        );
    }

    #[test]
    fn non_github_push_url_suppresses_the_fetch_github_association() {
        let (directory, repo) = init_repo("non-github-push-url");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        repo.remote("origin", "https://github.com/old-owner/old-repo.git")
            .unwrap();
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(
                "remote.origin.pushurl",
                "https://example.invalid/actual.git",
            )
            .unwrap();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.pushRemote"), "origin")
            .unwrap();

        let summary = read_summary(&directory.text()).unwrap();
        assert!(summary.github.is_none());
        assert_eq!(summary.github_association, "explicit");
    }

    #[test]
    fn multiple_fetch_urls_preserve_all_endpoints_and_use_the_first_for_fetch() {
        let (directory, repo) = init_repo("multiple-fetch-urls");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/repo.git");
        append_config(
            &repo,
            b"[remote \"origin\"]\n\turl = https://gitlab.com/other/repo.git\n",
        );

        let overview = read_overview(&directory.text()).unwrap();
        let remote = &overview.remotes[0];
        assert_eq!(remote.fetch_urls.len(), 2);
        assert_eq!(
            remote
                .fetch_urls
                .iter()
                .map(|endpoint| endpoint.url.as_str())
                .collect::<Vec<_>>(),
            vec![
                "https://github.com/owner/repo",
                "https://gitlab.com/other/repo"
            ]
        );
        assert_eq!(
            remote.fetch_urls[0]
                .github
                .as_ref()
                .map(|github| github.web_url.as_str()),
            Some("https://github.com/owner/repo")
        );
        assert!(remote.fetch_urls[1].github.is_none());
        assert_eq!(remote.push_urls.len(), 2);
        assert_eq!(remote.display_url, "https://github.com/owner/repo");
        assert_eq!(
            overview.summary.github.map(|github| github.web_url),
            Some("https://github.com/owner/repo".into())
        );
        assert_eq!(overview.summary.github_association, "unique");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert_eq!(
            detail.github_commit_url,
            Some(format!("https://github.com/owner/repo/commit/{oid}"))
        );
    }

    #[test]
    fn a_github_url_after_a_non_github_fetch_url_is_not_promoted_to_the_fetch_primary() {
        let (directory, repo) = init_repo("github-last-fetch-url");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://gitlab.com/other/repo.git");
        append_config(
            &repo,
            b"[remote \"origin\"]\n\turl = https://github.com/owner/repo.git\n",
        );

        let overview = read_overview(&directory.text()).unwrap();
        let remote = &overview.remotes[0];
        assert_eq!(remote.display_url, "https://gitlab.com/other/repo");
        assert!(remote.github.is_none());
        assert!(remote.fetch_urls[0].github.is_none());
        assert_eq!(
            remote.fetch_urls[1]
                .github
                .as_ref()
                .map(|github| github.web_url.as_str()),
            Some("https://github.com/owner/repo")
        );
        assert!(overview.summary.github.is_none());
        assert_eq!(overview.summary.github_association, "unresolved");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert!(detail.github_commit_url.is_none());
    }

    #[test]
    fn multiple_pushurls_to_different_repositories_suppress_the_association_and_commit_link() {
        let (directory, repo) = init_repo("multiple-push-different");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/fetch.git");
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.pushRemote"), "origin")
            .unwrap();
        append_config(
            &repo,
            b"[remote \"origin\"]\n\tpushurl = https://github.com/first/repo.git\n\tpushurl = https://github.com/second/repo.git\n",
        );

        let overview = read_overview(&directory.text()).unwrap();
        let remote = &overview.remotes[0];
        assert_eq!(remote.fetch_urls.len(), 1);
        assert_eq!(remote.fetch_urls[0].url, "https://github.com/owner/fetch");
        assert_eq!(remote.push_urls.len(), 2);
        assert_eq!(
            remote
                .push_urls
                .iter()
                .filter_map(|endpoint| endpoint.github.as_ref())
                .map(|github| github.web_url.as_str())
                .collect::<Vec<_>>(),
            vec![
                "https://github.com/first/repo",
                "https://github.com/second/repo"
            ]
        );
        assert!(overview.summary.github.is_none());
        assert_eq!(overview.summary.github_association, "explicit");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert!(detail.github_commit_url.is_none());
    }

    #[test]
    fn multiple_pushurls_to_the_same_repository_keep_the_explicit_push_association() {
        let (directory, repo) = init_repo("multiple-push-same");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/repo.git");
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.pushRemote"), "origin")
            .unwrap();
        append_config(
            &repo,
            b"[remote \"origin\"]\n\tpushurl = https://github.com/owner/repo.git\n\tpushurl = git@github.com:owner/repo.git\n",
        );

        let overview = read_overview(&directory.text()).unwrap();
        let remote = &overview.remotes[0];
        assert_eq!(remote.push_urls.len(), 2);
        assert_eq!(
            overview.summary.github.map(|github| github.web_url),
            Some("https://github.com/owner/repo".into())
        );
        assert_eq!(overview.summary.github_association, "explicit");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert_eq!(
            detail.github_commit_url,
            Some(format!("https://github.com/owner/repo/commit/{oid}"))
        );
    }

    #[test]
    fn an_unreadable_pushurl_is_not_reported_as_a_fetch_push_association() {
        let (directory, repo) = init_repo("unreadable-pushurl");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/repo.git");
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.pushRemote"), "origin")
            .unwrap();
        append_config(&repo, b"[remote \"origin\"]\n\tpushurl = \xff\n");

        let overview = read_overview(&directory.text()).unwrap();
        let remote = &overview.remotes[0];
        assert_eq!(remote.fetch_urls.len(), 1);
        assert!(remote.push_urls.is_empty());
        assert!(remote.urls_error.is_some());
        assert!(overview.remotes_error.is_some());
        assert!(overview.summary.github.is_none());
        assert_eq!(overview.summary.github_association, "explicit");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert!(detail.github_commit_url.is_none());
    }

    #[test]
    fn a_pushurl_only_remote_is_listed_and_can_supply_the_explicit_push_association() {
        let (directory, repo) = init_repo("pushurl-only");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        append_config(
            &repo,
            b"[remote \"publish\"]\n\tpushurl = https://github.com/owner/publish.git\n",
        );
        let branch_name = repo.head().unwrap().shorthand().unwrap().to_string();
        repo.config()
            .unwrap()
            .set_str(&format!("branch.{branch_name}.pushRemote"), "publish")
            .unwrap();

        let overview = read_overview(&directory.text()).unwrap();
        let remote = overview
            .remotes
            .iter()
            .find(|remote| remote.name == "publish")
            .expect("pushurl-only remote stays visible");
        assert!(remote.fetch_urls.is_empty());
        assert_eq!(remote.push_urls.len(), 1);
        assert_eq!(remote.push_urls[0].url, "https://github.com/owner/publish");
        assert_eq!(remote.display_url, "https://github.com/owner/publish");
        assert!(remote.github.is_none());
        assert_eq!(
            overview.summary.github.map(|github| github.web_url),
            Some("https://github.com/owner/publish".into())
        );
        assert_eq!(overview.summary.github_association, "explicit");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert!(detail.github_commit_url.is_none());
    }

    #[test]
    fn duplicate_remote_names_for_one_github_repo_remain_unambiguous() {
        let (directory, repo) = init_repo("same-github-repo");
        let oid = commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        repo.remote("origin", "https://github.com/owner/repo.git")
            .unwrap();
        repo.remote("upstream", "git@github.com:owner/repo.git")
            .unwrap();

        let summary = read_summary(&directory.text()).unwrap();
        assert_eq!(
            summary.github.map(|github| github.web_url),
            Some("https://github.com/owner/repo".into())
        );
        assert_eq!(summary.github_association, "unique");
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert_eq!(
            detail.github_commit_url,
            Some(format!("https://github.com/owner/repo/commit/{oid}"))
        );
    }

    #[test]
    fn commit_file_list_is_capped() {
        let (directory, repo) = init_repo("many-files");
        let mut index = repo.index().unwrap();
        for number in 0..(GIT_COMMIT_FILE_MAX + 5) {
            let name = format!("file-{number}.txt");
            std::fs::write(directory.path().join(&name), "x").unwrap();
            index.add_path(Path::new(&name)).unwrap();
        }
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let author = signature(1_700_000_000);
        let oid = repo
            .commit(Some("HEAD"), &author, &author, "many files", &tree, &[])
            .unwrap();

        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert_eq!(detail.files.len(), GIT_COMMIT_FILE_MAX);
        assert!(detail.files_truncated);
    }

    #[test]
    fn offset_beyond_history_returns_an_empty_page() {
        let (directory, repo) = init_repo("offset");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let page = read_commits(&directory.text(), None, 10, 10).unwrap();
        assert!(page.commits.is_empty());
        assert_eq!(page.next_offset, None);
    }

    #[test]
    fn unicode_project_paths_are_supported() {
        let directory = TestDir::new("路径-测试");
        let repo = Repository::init(directory.path()).unwrap();
        commit_file(&repo, "文件.txt", "内容", "中文提交", 1_700_000_000);
        let summary = read_summary(&directory.text()).unwrap();
        assert!(summary.repo_root.contains("路径-测试"));
        assert_eq!(summary.head.summary.as_deref(), Some("中文提交"));
    }

    #[test]
    fn oversized_commit_message_is_capped() {
        let (directory, repo) = init_repo("long-message");
        let message = "x".repeat(GIT_COMMIT_MESSAGE_MAX_BYTES + 1024);
        let oid = commit_file(&repo, "a.txt", "one", &message, 1_700_000_000);
        let detail = read_commit_detail(&directory.text(), &oid.to_string()).unwrap();
        assert!(detail.message.len() <= GIT_COMMIT_MESSAGE_MAX_BYTES);
        assert!(detail.message.ends_with('…'));
    }

    #[cfg(not(windows))]
    #[test]
    fn repository_paths_preserve_leading_and_trailing_whitespace() {
        let root = TestDir::new("whitespace-paths");
        for (name, message) in [
            ("repo", "plain repository"),
            (" repo", "leading-space repository"),
            ("repo ", "trailing-space repository"),
        ] {
            let path = root.path().join(name);
            let repo = Repository::init(&path).unwrap();
            commit_file(&repo, "a.txt", message, message, 1_700_000_000);
            let summary = read_summary(path.to_str().unwrap()).unwrap();
            assert_eq!(summary.head.summary.as_deref(), Some(message));
            assert_eq!(
                std::fs::canonicalize(&summary.repo_root).unwrap(),
                std::fs::canonicalize(&path).unwrap()
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_rejects_trailing_space_and_dot_aliases_instead_of_opening_plain_repo() {
        let root = TestDir::new("windows-whitespace-aliases");
        let plain = root.path().join("repo");
        let repo = Repository::init(&plain).unwrap();
        commit_file(&repo, "a.txt", "plain", "plain repository", 1_700_000_000);
        for alias in ["repo ", "repo."] {
            let error = read_summary(root.path().join(alias).to_str().unwrap()).unwrap_err();
            assert_eq!(error, GitError::InvalidProjectPath);
        }
        let summary = read_summary(plain.to_str().unwrap()).unwrap();
        assert_eq!(summary.head.summary.as_deref(), Some("plain repository"));
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_nested_directory_marks_the_search_partial() {
        use std::os::unix::fs::PermissionsExt;

        let root = TestDir::new("nested-permission");
        let workspace = root.path().join("workspace");
        Repository::init(workspace.join("readable")).unwrap();
        let blocked = workspace.join("blocked");
        Repository::init(&blocked).unwrap();
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).unwrap();
        let result = find_nested_repositories(workspace.to_str().unwrap());
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o755)).unwrap();

        let search = result.unwrap();
        assert_eq!(search.candidates.len(), 1);
        assert!(search.truncated);
    }

    #[test]
    fn remote_limits_are_disclosed_and_origin_is_never_capped_first() {
        let (directory, repo) = init_repo("remote-limit");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        for index in 0..32 {
            repo.remote(
                &format!("a-{index:02}"),
                &format!("https://example.com/owner/repo-{index}.git"),
            )
            .unwrap();
        }
        repo.remote("origin", "https://github.com/owner/primary.git")
            .unwrap();

        let overview = read_overview(&directory.text()).unwrap();
        assert_eq!(overview.remotes.len(), 32);
        assert!(overview.remotes_truncated);
        assert_eq!(overview.remotes[0].name, "origin");

        repo.remote_delete("a-31").unwrap();
        let overview = read_overview(&directory.text()).unwrap();
        assert_eq!(overview.remotes.len(), 32);
        assert!(!overview.remotes_truncated);
    }

    #[test]
    fn an_undecodable_remote_is_not_reported_as_no_remotes() {
        let (directory, repo) = init_repo("remote-degraded");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        let config_path = repo.path().join("config");
        drop(repo);
        let mut config = std::fs::OpenOptions::new()
            .append(true)
            .open(config_path)
            .unwrap();
        std::io::Write::write_all(&mut config, b"[remote \"origin\"]\n\turl = \xff\n").unwrap();
        drop(config);

        let overview = read_overview(&directory.text()).unwrap();
        assert!(overview.remotes.is_empty());
        assert!(overview.remotes_error.is_some());
        assert_eq!(overview.summary.head.summary.as_deref(), Some("base"));
    }

    #[test]
    fn an_undecodable_remote_name_marks_a_partial_remote_list() {
        let (directory, repo) = init_repo("remote-name-degraded");
        commit_file(&repo, "a.txt", "one", "base", 1_700_000_000);
        set_origin(&repo, "https://github.com/owner/repo.git");
        let config_path = repo.path().join("config");
        drop(repo);
        let mut config = std::fs::OpenOptions::new()
            .append(true)
            .open(config_path)
            .unwrap();
        std::io::Write::write_all(
            &mut config,
            b"[remote \"\xff\"]\n\turl = https://example.com/other.git\n",
        )
        .unwrap();
        drop(config);

        let overview = read_overview(&directory.text()).unwrap();
        assert_eq!(overview.remotes.len(), 1);
        assert_eq!(overview.remotes[0].name, "origin");
        assert!(overview.remotes_error.is_some());
    }

    #[test]
    fn later_pages_use_the_original_tip_after_head_moves() {
        let (directory, repo) = init_repo("moving-head-snapshot");
        for index in 0..60 {
            commit_file(
                &repo,
                "a.txt",
                &index.to_string(),
                &format!("commit-{index}"),
                1_700_000_000 + index,
            );
        }
        let first = read_commits_with_snapshot(&directory.text(), None, 0, 30, None).unwrap();
        assert_eq!(first.walk_tips.len(), 1);
        let tips = first.walk_tips.clone();
        let next = first.next_offset.unwrap();
        let mut visible = first
            .commits
            .iter()
            .map(|commit| commit.oid.clone())
            .collect::<Vec<_>>();

        let external = commit_file(
            &repo,
            "a.txt",
            "external",
            "external commit between pages",
            1_700_000_100,
        );
        let second =
            read_commits_with_snapshot(&directory.text(), None, next, 30, Some(tips.as_slice()))
                .unwrap();
        assert!(!second
            .commits
            .iter()
            .any(|commit| commit.oid == external.to_string()));
        visible.extend(second.commits.iter().map(|commit| commit.oid.clone()));
        let unique = visible.iter().collect::<std::collections::HashSet<_>>();
        assert_eq!(visible.len(), 60);
        assert_eq!(unique.len(), visible.len());
    }

    #[test]
    fn equal_timestamp_snapshot_pages_cover_every_commit() {
        let (directory, repo) = init_repo("equal-time-snapshot");
        let expected = (0..137)
            .map(|index| {
                commit_file(
                    &repo,
                    "a.txt",
                    &index.to_string(),
                    &format!("commit-{index}"),
                    1_700_000_000,
                )
                .to_string()
            })
            .collect::<std::collections::HashSet<_>>();
        let mut offset = 0;
        let mut tips = None;
        let mut actual = Vec::new();
        loop {
            let page =
                read_commits_with_snapshot(&directory.text(), None, offset, 17, tips.as_deref())
                    .unwrap();
            if tips.is_none() {
                tips = Some(page.walk_tips.clone());
            }
            actual.extend(page.commits.into_iter().map(|commit| commit.oid));
            match page.next_offset {
                Some(next) => offset = next,
                None => break,
            }
        }
        let unique = actual
            .iter()
            .cloned()
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(actual.len(), 137);
        assert_eq!(unique, expected);
    }

    #[test]
    fn an_invalid_walk_snapshot_requires_a_refresh() {
        let (directory, _repo) = init_repo("bad-walk-snapshot");
        let invalid = vec!["not-an-oid".to_string()];
        assert!(matches!(
            read_commits_with_snapshot(&directory.text(), None, 0, 10, Some(&invalid)),
            Err(GitError::InvalidArgument(_))
        ));
        let oversized = vec!["a".repeat(40); GIT_REF_MAX + 1];
        assert!(matches!(
            read_commits_with_snapshot(&directory.text(), None, 0, 10, Some(&oversized)),
            Err(GitError::InvalidArgument(_))
        ));
    }
}
