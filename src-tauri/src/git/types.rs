use serde::Serialize;
use std::fmt;

pub const GIT_COMMIT_PAGE_DEFAULT: usize = 30;
pub const GIT_COMMIT_PAGE_MAX: usize = 100;
pub const GIT_COMMIT_OFFSET_MAX: usize = 10_000;
pub const GIT_COMMIT_MESSAGE_MAX_BYTES: usize = 64 * 1024;
pub const GIT_COMMIT_FILE_MAX: usize = 500;
pub const GIT_REF_MAX: usize = 500;
pub const GIT_TEXT_FIELD_MAX_BYTES: usize = 4 * 1024;

/// Errors returned by the read-only Git layer. Details are sanitized before
/// they are shown or logged, and never include remote credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitError {
    NotRepository,
    InvalidProjectPath,
    PermissionDenied,
    RepositoryCorrupt(String),
    NotFound(String),
    InvalidArgument(String),
    Timeout,
    Busy,
    Io(String),
}

impl GitError {
    fn detail(value: &str) -> String {
        sanitize_text(value, 500)
    }
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRepository => write!(f, "当前项目不是 Git 仓库"),
            Self::InvalidProjectPath => write!(f, "项目目录不存在或不可用"),
            Self::PermissionDenied => write!(f, "没有读取该项目或 Git 仓库的权限"),
            Self::RepositoryCorrupt(detail) => {
                write!(f, "Git 仓库读取失败: {}", Self::detail(detail))
            }
            Self::NotFound(detail) => write!(f, "未找到 Git 对象: {}", Self::detail(detail)),
            Self::InvalidArgument(detail) => write!(f, "Git 参数无效: {}", Self::detail(detail)),
            Self::Timeout => write!(f, "Git 读取超时，请稍后重试"),
            Self::Busy => write!(f, "Git 读取任务繁忙，请稍后重试"),
            Self::Io(detail) => write!(f, "读取 Git 仓库失败: {}", Self::detail(detail)),
        }
    }
}

impl std::error::Error for GitError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubRepo {
    pub owner: String,
    pub repo: String,
    pub web_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHead {
    /// `branch`, `detached` or `unborn`.
    pub state: String,
    pub branch: Option<String>,
    pub oid: Option<String>,
    pub short_oid: Option<String>,
    pub summary: Option<String>,
    pub committed_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitSummary {
    pub repo_root: String,
    pub is_bare: bool,
    pub is_worktree: bool,
    pub is_shallow: bool,
    pub head: GitHead,
    pub github: Option<GitHubRepo>,
    /// `explicit`, `unique`, `unresolved` or `unreadable`. This describes the
    /// branch association separately from the readable remote inventory.
    pub github_association: String,
}

/// A repository found below a project directory. The Git panel only uses this
/// list when the project itself is not inside a repository. Commit metadata is
/// included so an empty nested repository is not mistaken for the only choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRepoCandidate {
    pub path: String,
    pub name: String,
    pub branch: Option<String>,
    pub short_oid: Option<String>,
    pub has_commits: bool,
    pub github: Option<GitHubRepo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRepositorySearch {
    pub candidates: Vec<GitRepoCandidate>,
    /// A safety limit or an unreadable entry prevented an exhaustive scan. The
    /// UI must not auto-select from, or present, this partial inventory as if
    /// no other repositories exist.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitStatusCounts {
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    pub conflicted: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitUpstream {
    pub name: String,
    pub oid: String,
    pub short_oid: String,
    pub ahead: usize,
    pub behind: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRemoteUrl {
    /// Credential-free display form of one configured remote URL.
    pub url: String,
    /// GitHub identity for this URL, when it is a validated github.com URL.
    pub github: Option<GitHubRepo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRemote {
    pub name: String,
    /// The first fetch URL. Kept for callers that only need one display URL.
    pub display_url: String,
    /// GitHub identity of the first fetch URL, if any.
    pub github: Option<GitHubRepo>,
    /// All configured `remote.<name>.url` values, in config order. Git uses
    /// the first for fetch; later values are additional push destinations.
    #[serde(default)]
    pub fetch_urls: Vec<GitRemoteUrl>,
    /// Effective push destinations: all `pushurl` values when present,
    /// otherwise all `url` values. Entries carry their own GitHub identity.
    #[serde(default)]
    pub push_urls: Vec<GitRemoteUrl>,
    /// A per-remote warning when some URL value could not be decoded or shown.
    #[serde(default)]
    pub urls_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitOverview {
    pub summary: GitSummary,
    pub upstream: Option<GitUpstream>,
    /// `None` for bare repositories, repositories without a worktree, or an
    /// unavailable status. The latter is explained by `status_error` so a bad
    /// index does not hide otherwise readable commits.
    pub status: Option<GitStatusCounts>,
    pub status_error: Option<String>,
    pub stash_count: Option<usize>,
    /// `clean`, `merge`, `rebase`, `cherry-pick`, `revert`, `bisect` or `apply`.
    pub state: String,
    pub remotes: Vec<GitRemote>,
    /// True when only the first remote page could be returned.
    pub remotes_truncated: bool,
    /// Distinguishes an unreadable/partially readable remote configuration from
    /// a repository that genuinely has no remotes.
    pub remotes_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCommitSummary {
    pub oid: String,
    pub short_oid: String,
    pub summary: String,
    pub author_name: String,
    pub authored_at: i64,
    pub parents: Vec<String>,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCommitList {
    pub commits: Vec<GitCommitSummary>,
    pub next_offset: Option<usize>,
    /// True when the offset safety limit prevents walking further history.
    /// Without this flag the UI would either stop silently or request the same
    /// clamped offset repeatedly.
    pub history_truncated: bool,
    /// Resolved local branch tips for this walk. Later pages pass the same tips
    /// back so an external commit cannot shift the offset under the reader.
    pub walk_tips: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitFileChange {
    pub path: String,
    pub old_path: Option<String>,
    /// `added`, `deleted`, `modified`, `renamed`, `copied`, `typechange` or `changed`.
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCommitDetail {
    pub oid: String,
    pub short_oid: String,
    pub summary: String,
    pub message: String,
    pub author_name: String,
    pub authored_at: i64,
    pub committed_at: i64,
    pub parents: Vec<String>,
    pub files: Vec<GitFileChange>,
    pub files_truncated: bool,
    pub github_commit_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitBranchRef {
    /// Lossy display text. Callers must not submit it when `selectable` is false.
    pub name: String,
    pub selectable: bool,
    pub oid: String,
    pub short_oid: String,
    pub is_head: bool,
    pub committed_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitTagRef {
    pub name: String,
    pub oid: Option<String>,
    pub short_oid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRefs {
    pub branches: Vec<GitBranchRef>,
    pub tags: Vec<GitTagRef>,
    pub truncated: bool,
}

pub fn short_oid(oid: &str) -> String {
    oid.chars().take(8).collect()
}

pub fn clamp_commit_limit(limit: Option<usize>) -> usize {
    limit
        .unwrap_or(GIT_COMMIT_PAGE_DEFAULT)
        .clamp(1, GIT_COMMIT_PAGE_MAX)
}

pub fn clamp_commit_offset(offset: Option<usize>) -> usize {
    offset.unwrap_or(0).min(GIT_COMMIT_OFFSET_MAX)
}

/// Make repository-provided text safe to display: drop NUL and most control
/// characters, keep line breaks and tabs, enforce a byte cap and trim the tail.
pub fn sanitize_text(raw: &str, max_bytes: usize) -> String {
    if max_bytes == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut truncated = false;
    for ch in raw.chars() {
        let ch = if ch == '\0' || (ch.is_control() && ch != '\n' && ch != '\t') {
            '\u{FFFD}'
        } else {
            ch
        };
        if out.len() + ch.len_utf8() > max_bytes {
            truncated = true;
            break;
        }
        out.push(ch);
    }
    if truncated {
        while matches!(out.chars().next_back(), Some(' ' | '\t' | '\n')) {
            out.pop();
        }
        if max_bytes >= '…'.len_utf8() {
            while out.len() + '…'.len_utf8() > max_bytes {
                out.pop();
            }
            out.push('…');
        }
    }
    out.trim_end().to_string()
}

fn valid_github_owner(owner: &str) -> bool {
    !owner.is_empty()
        && owner.len() <= 100
        && !owner.starts_with('-')
        && !owner.ends_with('-')
        && owner
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
}

fn valid_github_repo(repo: &str) -> bool {
    !repo.is_empty()
        && repo.len() <= 100
        && repo != "."
        && repo != ".."
        && !repo.contains("..")
        && repo
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

/// Parse a Git remote URL into an `owner/repo` pair. Only github.com remotes
/// are accepted; credentials, ports and query strings are discarded.
pub fn parse_github_remote(raw: &str) -> Option<GitHubRepo> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > GIT_TEXT_FIELD_MAX_BYTES
        || trimmed
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return None;
    }

    let (host, path) = if let Some(scheme_end) = trimmed.find("://") {
        let scheme = &trimmed[..scheme_end];
        if !matches!(
            scheme.to_ascii_lowercase().as_str(),
            "http" | "https" | "ssh" | "git"
        ) {
            return None;
        }
        let rest = &trimmed[scheme_end + 3..];
        let (authority, path) = rest.split_once('/')?;
        let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        let host = host.split(':').next()?;
        (host, path)
    } else {
        let colon = trimmed.find(':')?;
        let authority = &trimmed[..colon];
        if authority.contains('/') {
            return None;
        }
        let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        (host, &trimmed[colon + 1..])
    };

    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host != "github.com" && host != "www.github.com" {
        return None;
    }

    let path = path.split(['?', '#']).next()?.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let mut segments = path.split('/');
    let owner = segments.next()?;
    let repo = segments.next()?;
    if segments.next().is_some() || !valid_github_owner(owner) || !valid_github_repo(repo) {
        return None;
    }

    Some(GitHubRepo {
        owner: owner.to_string(),
        repo: repo.to_string(),
        web_url: format!("https://github.com/{owner}/{repo}"),
    })
}

/// Produce a credential-free display form for any remote URL. URL scheme
/// components keep their port because that is part of the configured address.
/// Local filesystem paths are returned unchanged; they are not URLs and must
/// not lose a real `.git` suffix or a `#`/`?` character.
pub fn sanitize_remote_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > GIT_TEXT_FIELD_MAX_BYTES
        || trimmed
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return None;
    }

    if let Some(scheme_end) = trimmed.find("://") {
        let scheme = &trimmed[..scheme_end];
        if !matches!(
            scheme.to_ascii_lowercase().as_str(),
            "http" | "https" | "ssh" | "git"
        ) {
            return None;
        }
        let rest = &trimmed[scheme_end + 3..];
        let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
        let authority = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        if authority.is_empty() || authority.chars().any(|ch| ch.is_control()) {
            return None;
        }
        let path = path
            .split(['?', '#'])
            .next()
            .unwrap_or("")
            .trim_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);
        let scheme = scheme.to_ascii_lowercase();
        if path.is_empty() {
            Some(format!("{scheme}://{authority}"))
        } else {
            Some(format!("{scheme}://{authority}/{path}"))
        }
    } else if let Some(colon) = trimmed.find(':') {
        let authority = &trimmed[..colon];
        if authority.contains('/') {
            // A slash before the colon cannot be an scp-like host; treat it as
            // a local path rather than truncating or rewriting it.
            return Some(trimmed.to_string());
        }
        let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        if host.is_empty() {
            return None;
        }
        let path = &trimmed[colon + 1..];
        if authority.len() == 1 && authority.chars().all(|ch| ch.is_ascii_alphabetic()) {
            // Windows drive path such as C:\repo.git, C:/repo.git or C:repo.git.
            return Some(trimmed.to_string());
        }
        let path = path_without_query(path).trim_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);
        if path.is_empty() {
            Some(host.to_string())
        } else {
            Some(format!("{host}:{path}"))
        }
    } else {
        // Local filesystem path; preserve it exactly.
        Some(trimmed.to_string())
    }
}

fn path_without_query(path: &str) -> &str {
    path.split(['?', '#'])
        .next()
        .unwrap_or("")
        .trim_matches('/')
}

/// Only GitHub HTTPS links are allowed to leave the app. No userinfo, port,
/// query, fragment, backslash or dot segments.
pub fn is_allowed_external_url(url: &str) -> bool {
    if url.is_empty()
        || url.len() > GIT_TEXT_FIELD_MAX_BYTES
        || url.chars().any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return false;
    }
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let Some((authority, path)) = rest.split_once('/') else {
        return false;
    };
    if !authority.eq_ignore_ascii_case("github.com") {
        return false;
    }
    if path.is_empty() || path.contains('\\') || path.contains("//") {
        return false;
    }
    if path.contains('?') || path.contains('#') {
        return false;
    }
    path.split('/')
        .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn github(owner: &str, repo: &str) -> Option<GitHubRepo> {
        Some(GitHubRepo {
            owner: owner.into(),
            repo: repo.into(),
            web_url: format!("https://github.com/{owner}/{repo}"),
        })
    }

    #[test]
    fn parses_common_github_remote_forms() {
        for remote in [
            "https://github.com/zhumengkang/claude-session-manager.git",
            "https://github.com/zhumengkang/claude-session-manager",
            "https://github.com/zhumengkang/claude-session-manager/",
            "ssh://git@github.com/zhumengkang/claude-session-manager.git",
            "git@github.com:zhumengkang/claude-session-manager.git",
            "https://www.github.com/zhumengkang/claude-session-manager",
        ] {
            assert_eq!(
                parse_github_remote(remote),
                github("zhumengkang", "claude-session-manager"),
                "{remote}"
            );
        }
    }

    #[test]
    fn strips_credentials_ports_and_query_from_github_remote() {
        assert_eq!(
            parse_github_remote("https://user:secret@github.com:443/owner/repo.git?ref=main"),
            github("owner", "repo")
        );
    }

    #[test]
    fn rejects_non_github_or_malformed_remotes() {
        for remote in [
            "",
            "https://gitlab.com/owner/repo.git",
            "https://github.com.evil.example/owner/repo",
            "https://github.com@evil.example/owner/repo",
            "https://github.com/owner",
            "https://github.com/owner/repo/tree/main",
            "https://github.com/-bad/repo",
            "https://github.com/owner/re po",
            "/local/path/repo.git",
            "file:///tmp/repo.git",
        ] {
            assert_eq!(parse_github_remote(remote), None, "{remote}");
        }
    }

    #[test]
    fn sanitizes_remote_urls_for_display() {
        assert_eq!(
            sanitize_remote_url("https://user:token@github.com/owner/repo.git").as_deref(),
            Some("https://github.com/owner/repo")
        );
        assert_eq!(
            sanitize_remote_url("git@gitlab.com:group/repo.git?x=1").as_deref(),
            Some("gitlab.com:group/repo")
        );
        assert_eq!(
            sanitize_remote_url("ssh://git@example.com:2222/team/repo.git").as_deref(),
            Some("ssh://example.com:2222/team/repo")
        );
        assert_eq!(
            sanitize_remote_url("/srv/git/project.git").as_deref(),
            Some("/srv/git/project.git")
        );
        assert_eq!(
            sanitize_remote_url("/srv/git/repo#release?.git").as_deref(),
            Some("/srv/git/repo#release?.git")
        );
        assert_eq!(
            sanitize_remote_url("C:\\repos\\project.git").as_deref(),
            Some("C:\\repos\\project.git")
        );
        assert_eq!(
            sanitize_remote_url("C:/repos/project.git").as_deref(),
            Some("C:/repos/project.git")
        );
        assert_eq!(
            sanitize_remote_url("C:relative/repo.git").as_deref(),
            Some("C:relative/repo.git")
        );
        assert_eq!(sanitize_remote_url("bad url"), None);
    }

    #[test]
    fn allowlist_only_accepts_github_https_pages() {
        for url in [
            "https://github.com/owner/repo",
            "https://github.com/owner/repo/commit/0123456789abcdef",
            "https://github.com/owner/repo/tree/feature%2Fbranch",
        ] {
            assert!(is_allowed_external_url(url), "{url}");
        }
        for url in [
            "http://github.com/owner/repo",
            "https://github.com",
            "https://github.com/",
            "https://github.com.evil.example/owner/repo",
            "https://github.com@evil.example/owner/repo",
            "https://github.com:443/owner/repo",
            "https://github.com/owner/repo?tab=readme",
            "https://github.com/owner/repo#readme",
            "https://github.com/../etc/passwd",
            "https://github.com/owner//repo",
            "file:///etc/passwd",
        ] {
            assert!(!is_allowed_external_url(url), "{url}");
        }
    }

    #[test]
    fn sanitize_text_replaces_controls_and_caps_bytes() {
        assert_eq!(sanitize_text("a\u{0}b\nc", 32), "a\u{FFFD}b\nc");
        let capped = sanitize_text("abcdefghij", 5);
        assert!(capped.len() <= 5);
        assert!(capped.ends_with('…'));
        assert_eq!(sanitize_text("abc", 0), "");
    }

    #[test]
    fn clamps_paging_arguments() {
        assert_eq!(clamp_commit_limit(None), GIT_COMMIT_PAGE_DEFAULT);
        assert_eq!(clamp_commit_limit(Some(0)), 1);
        assert_eq!(clamp_commit_limit(Some(9999)), GIT_COMMIT_PAGE_MAX);
        assert_eq!(clamp_commit_offset(None), 0);
        assert_eq!(clamp_commit_offset(Some(usize::MAX)), GIT_COMMIT_OFFSET_MAX);
    }

    #[test]
    fn short_oid_is_eight_characters() {
        assert_eq!(short_oid("0123456789abcdef"), "01234567");
        assert_eq!(short_oid("abc"), "abc");
    }
}
