# SOP: GitHub Push

## Purpose
Standard process for pushing code changes to GitHub with proper commit messages and CI verification.

## Prerequisites
- Clean working directory
- All tests passing locally
- Branch is up to date with main

## Steps

1. **Stage changes**
   ```bash
   git add -A
   ```

2. **Verify changes**
   ```bash
   git diff --cached --stat
   ```

3. **Commit with conventional message**
   ```bash
   git commit -m "type(scope): description

   - Detail 1
   - Detail 2

   Closes #ISSUE_NUMBER"
   ```

   Types: feat, fix, docs, style, refactor, test, chore, perf, ci, build

4. **Push to remote**
   ```bash
   git push origin BRANCH_NAME
   ```

5. **Verify CI**
   - Check GitHub Actions
   - Wait for all checks to pass
   - Fix any failures before proceeding

6. **Create PR** (if not pushing directly to main)
   ```bash
   gh pr create --title "type(scope): description" --body "## Changes\n- Change 1\n- Change 2\n\n## Testing\n- Test 1\n- Test 2"
   ```

## Commit Message Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Examples
```
feat(api): add chat endpoint with streaming support

- Implement Server-Sent Events for token streaming
- Add request validation with detailed errors
- Include rate limiting per tenant

Closes #142
```

```
fix(voice): handle empty audio buffer in faster-whisper

- Return early with empty transcription
- Add logging for debugging
- Update tests

Fixes #156
```

## Emergency Hotfix Process

For production hotfixes only:

1. Create hotfix branch from main: `git checkout -b hotfix/description main`
2. Make minimal fix
3. Test thoroughly
4. Push and create PR targeting main
4. Get one approval from senior engineer
5. Merge and deploy
6. Backport to develop if needed

## Do Not

- ❌ Force push to shared branches
- ❌ Commit directly to main (except hotfixes)
- ❌ Skip CI verification
- ❌ Include secrets in commits
- ❌ Write vague commit messages ("fix stuff", "updates")