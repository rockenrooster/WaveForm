# Publishes a release: builds and checks it here, commits, tags v<version> and pushes. GitHub Actions then builds the
# installer again from the tag and publishes it with the signed update manifest (.github\workflows\release.yml).
#
#   .\release.ps1                     next build number (x.y.z.W+1)
#   .\release.ps1 -Version 0.2.0.0    that version
#   .\release.ps1 -AllowNew           also when files git does not know yet go in (a new scene): it lists them
param(
    [ValidatePattern('^\d+\.\d+\.\d+\.\d+$')]
    [string]$Version,
    [string]$Message,
    [switch]$AllowNew
)

$ErrorActionPreference = "Stop"

function RunGit {
    & git @args
    if ($LASTEXITCODE -ne 0) { throw "git $($args -join ' ') failed" }
}

Push-Location $PSScriptRoot
try {
    $branch = (git branch --show-current).Trim()
    if (!$branch) { throw "Not on a branch." }
    if (!(git remote get-url origin 2>$null)) { throw "No git remote named origin." }
    # The repository is public, and a commit carries its author's email: only GitHub's private address goes out.
    if ((git config user.email) -notmatch '@users\.noreply\.github\.com$') {
        throw "git user.email is not a users.noreply.github.com address. Set it for this repository: git config user.email <id>+<login>@users.noreply.github.com"
    }
    # A file nobody meant to publish (a test picture, a clip, a note) must not go out with a release unseen.
    $new = @(git ls-files --others --exclude-standard)
    if ($new) {
        Write-Host "New files going into the public repository:`n  $($new -join "`n  ")" -ForegroundColor Yellow
        if (!$AllowNew) { throw "New files would be published. Add them to .gitignore, delete them, or run again with -AllowNew." }
    }

    if ($Version) { & .\build.ps1 -Version $Version } else { & .\build.ps1 }
    $Version = (Get-Content ui\VERSION -Raw).Trim()
    $tag = "v$Version"
    if (git tag --list $tag) { throw "Tag $tag exists already." }
    if (git ls-remote --tags origin "refs/tags/$tag") { throw "Remote tag $tag exists already." }

    RunGit add -A
    git diff --cached --quiet
    if ($LASTEXITCODE -eq 1) { RunGit commit -m ($Message ? $Message : "Release $tag") }
    # Every commit about to go out, not only this one: one made with another git setup may carry a private email.
    $emails = @(git log "origin/$branch..HEAD" --format="%ae%n%ce" | Sort-Object -Unique)
    $private = @($emails | Where-Object { $_ -and $_ -notmatch '@users\.noreply\.github\.com$' })
    if ($private) { throw "$($private.Count) address(es) that are not GitHub noreply ones are in the commits to push. Fix their author first (git commit --amend --reset-author for the last)." }
    RunGit push -u origin $branch
    RunGit tag $tag
    RunGit push origin $tag
    Write-Host "Pushed $branch and $tag. GitHub Actions builds and publishes the release." -ForegroundColor Green
}
finally {
    Pop-Location
}
