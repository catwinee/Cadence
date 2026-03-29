#!/usr/bin/env bash
set -euo pipefail

HANDOFF_BRANCH="_handoff"
HANDOFF_DIR="handoff"
VALID_ROLES=("spec" "review" "code")

# ── helpers ────────────────────────────────────────────────────────────────────

die()  { echo "error: $*" >&2; exit 1; }
info() { echo "· $*"; }

validate_role() {
  local role="$1"
  for r in "${VALID_ROLES[@]}"; do
    [[ "$r" == "$role" ]] && return 0
  done
  die "invalid role '$role'. Must be one of: ${VALID_ROLES[*]}"
}

branch_exists() {
  git rev-parse --verify "$HANDOFF_BRANCH" &>/dev/null
}

# ── commands ───────────────────────────────────────────────────────────────────

cmd_init() {
  if branch_exists; then
    info "Branch '$HANDOFF_BRANCH' already exists."
    return 0
  fi

  info "Creating orphan branch '$HANDOFF_BRANCH'..."

  # Build an empty tree, then create the initial commit with placeholder files
  local empty_tree
  empty_tree=$(git mktree </dev/null)

  local commit
  commit=$(git commit-tree "$empty_tree" -m "init handoff branch")
  git update-ref "refs/heads/$HANDOFF_BRANCH" "$commit"

  # Seed each role's handoff file with a minimal template
  for role in "${VALID_ROLES[@]}"; do
    local capitalized
    capitalized="$(echo "$role" | awk '{print toupper(substr($0,1,1)) substr($0,2)}')"
    local content
    content=$(cat <<EOF
# Handoff — ${capitalized} Agent

Last updated: (never)

## Current Milestone
(none)

## What's Done
(nothing yet)

## What's In Progress
(nothing)

## Blocking Issues
(none)

## Decisions Not Yet in Formal Docs
(none)
EOF
)
    _commit_file "HANDOFF-${role}.md" "$content" "seed HANDOFF-${role}.md" "$role"
  done

  info "Branch '$HANDOFF_BRANCH' initialised with seed files."
}

cmd_read() {
  branch_exists || die "Branch '$HANDOFF_BRANCH' does not exist. Run '$0 init' first."

  mkdir -p "$HANDOFF_DIR"

  if [[ $# -eq 0 ]]; then
    for role in "${VALID_ROLES[@]}"; do
      local file="HANDOFF-${role}.md"
      if git cat-file -e "${HANDOFF_BRANCH}:${file}" 2>/dev/null; then
        git show "${HANDOFF_BRANCH}:${file}" > "${HANDOFF_DIR}/${file}"
        echo "━━━ ${file} ━━━"
        cat "${HANDOFF_DIR}/${file}"
        echo ""
      fi
    done
    info "Files written to ${HANDOFF_DIR}/ for human review."
  else
    validate_role "$1"
    local file="HANDOFF-${1}.md"
    git cat-file -e "${HANDOFF_BRANCH}:${file}" 2>/dev/null \
      || die "File '$file' not found on branch '$HANDOFF_BRANCH'."
    git show "${HANDOFF_BRANCH}:${file}" > "${HANDOFF_DIR}/${file}"
    cat "${HANDOFF_DIR}/${file}"
    info "File written to ${HANDOFF_DIR}/${file}"
  fi
}

cmd_write() {
  branch_exists || die "Branch '$HANDOFF_BRANCH' does not exist. Run '$0 init' first."
  [[ $# -ge 2 ]] || die "Usage: $0 write <role> <message> [--file <path>]"

  local role="$1"; shift
  validate_role "$role"
  local message="$1"; shift

  local file="HANDOFF-${role}.md"
  local source_path="${HANDOFF_DIR}/${file}"

  # Optional: --file <path> to read from a different location
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --file) source_path="$2"; shift 2 ;;
      *) die "Unknown option: $1" ;;
    esac
  done

  [[ -f "$source_path" ]] || die "File '$source_path' not found. Create it first, then run this command."

  local content
  content=$(cat "$source_path")
  _commit_file "$file" "$content" "handoff(${role}): ${message}" "$role"

  info "Committed '$file' to '$HANDOFF_BRANCH': ${message}"
  info "Working copy retained at '$source_path' for human review."
}

cmd_log() {
  branch_exists || die "Branch '$HANDOFF_BRANCH' does not exist. Run '$0 init' first."

  local limit=20
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --limit) limit="$2"; shift 2 ;;
      *) die "Unknown option: $1" ;;
    esac
  done

  git log "$HANDOFF_BRANCH" --oneline --max-count="$limit"
}

# ── internal: commit a file to _handoff without switching branches ─────────────

_commit_file() {
  local filepath="$1"
  local content="$2"
  local message="$3"
  local role="${4:-}"

  local blob
  blob=$(printf '%s' "$content" | git hash-object -w --stdin)

  local parent_commit current_tree
  parent_commit=$(git rev-parse "$HANDOFF_BRANCH")
  current_tree=$(git rev-parse "${HANDOFF_BRANCH}^{tree}" 2>/dev/null || git mktree </dev/null)

  local new_tree
  new_tree=$(git ls-tree "$current_tree" \
    | grep -v "	${filepath}$" || true; \
    printf "100644 blob %s\t%s\n" "$blob" "$filepath") 
  new_tree=$(echo "$new_tree" | git mktree)

  local new_commit
  if [[ -n "$role" ]]; then
    local author_name
    author_name="$(echo "$role" | awk '{print toupper(substr($0,1,1)) substr($0,2)}') Agent"
    local author_email="${role}@ultra-todo.local"
    new_commit=$(GIT_AUTHOR_NAME="$author_name" GIT_AUTHOR_EMAIL="$author_email" \
      GIT_COMMITTER_NAME="$author_name" GIT_COMMITTER_EMAIL="$author_email" \
      git commit-tree "$new_tree" -p "$parent_commit" -m "$message")
  else
    new_commit=$(git commit-tree "$new_tree" -p "$parent_commit" -m "$message")
  fi

  git update-ref "refs/heads/$HANDOFF_BRANCH" "$new_commit"
}

# ── dispatch ───────────────────────────────────────────────────────────────────

usage() {
  cat <<EOF
Usage: $0 <command> [args]

Commands:
  init                         Create the orphan '$HANDOFF_BRANCH' branch (one-time setup)
  read  [spec|review|code]     Read handoff(s) from '$HANDOFF_BRANCH' and dump to ${HANDOFF_DIR}/
  write <role> "<message>"     Commit ${HANDOFF_DIR}/HANDOFF-<role>.md to '$HANDOFF_BRANCH'
  log   [--limit N]            Show handoff commit history (default: last 20)

Roles: ${VALID_ROLES[*]}

The '${HANDOFF_DIR}/' directory is .gitignored (not tracked on main).
'read' dumps files there for human review; 'write' commits them to '${HANDOFF_BRANCH}' for persistence.

Examples:
  $0 init
  $0 read                     # read all handoff files
  $0 read code                # read Code Agent's handoff only
  $0 write spec "requirements v1 finalised"  # reads from ${HANDOFF_DIR}/HANDOFF-spec.md
  $0 log --limit 5
EOF
}

[[ $# -ge 1 ]] || { usage; exit 1; }

command="$1"; shift
case "$command" in
  init)  cmd_init "$@" ;;
  read)  cmd_read "$@" ;;
  write) cmd_write "$@" ;;
  log)   cmd_log "$@" ;;
  -h|--help|help) usage ;;
  *) die "Unknown command: $command. Run '$0 help' for usage." ;;
esac
