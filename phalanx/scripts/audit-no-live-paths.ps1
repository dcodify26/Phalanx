#!/usr/bin/env pwsh
# COMPL-03 audit: refuse any PR introducing live-broker code paths.
#
# Exits 0 when the source tree is clean of forbidden patterns.
# Exits 1 (non-zero) on any forbidden match outside the allow-list.
#
# Forbidden patterns:
#   - live_unsafe                              (the absent-by-design feature)
#   - cfg(feature = "live_unsafe")             (would gate live code paths)
#   - AccountKind::Live                        (the absent-by-design variant)
#   - mt4live / OANDA live / IB Gateway Live   (broker-live URL patterns)
#
# Allow-listed paths (these legitimately mention the patterns to enforce
# the prohibition: comments, docs, the audit script itself, the
# compile-fail fixture, the trybuild harness, the host Cargo.toml's
# COMPL-03 marker comment, and the workspace Cargo.toml's marker comment):
#
#   - src-tauri/Cargo.toml                                (workspace marker)
#   - src-tauri/src/Cargo.toml                            (host [features] marker)
#   - src-tauri/src/tests/compile_fail/                   (the absent-Live fixture)
#   - src-tauri/src/tests/trybuild.rs                     (the harness)
#   - src-tauri/crates/phalanx-domain/src/account.rs      (the doc comment naming Live)
#   - src-tauri/crates/phalanx-domain/src/disclaimer.rs   (mentions "live broker" in copy)
#   - scripts/audit-no-live-paths.ps1                     (this script)
#   - resources/disclaimer/                               (disclaimer copy)
#
# Invocation (CI runs this in pwsh):
#   pwsh ./scripts/audit-no-live-paths.ps1
#
# See .planning/phases/00-foundation-compliance-gates/00-RESEARCH.md
# section 5.2 for the COMPL-03 compile-time-absent doctrine.

$ErrorActionPreference = "Stop"

# Audit always runs against the current working directory. Tests that
# plant a regression set their CWD to a tempdir before invoking this.

$forbiddenPatterns = @(
    'live_unsafe',
    'cfg\(feature\s*=\s*"live_unsafe"\)',
    'AccountKind::Live',
    'mt4live',
    'OANDA\s+live',
    'IB\s+Gateway\s+Live'
)

# Search Rust + TS + TOML source roots.
$searchRoots = @('src-tauri/src', 'src-tauri/crates', 'src-tauri/Cargo.toml', 'src')

# Allow-listed paths. Match against the path normalised to forward
# slashes + made relative to the audit's CWD.
$excludePaths = @(
    'src-tauri/Cargo.toml',
    'src-tauri/src/Cargo.toml',
    'src-tauri/src/tests/compile_fail',
    'src-tauri/src/tests/trybuild.rs',
    'src-tauri/src/config.rs',                                    # Plan 02 doc comment explains COMPL-03 invariant
    'src-tauri/crates/phalanx-domain/src/account.rs',
    'src-tauri/crates/phalanx-domain/src/disclaimer.rs',
    'src-tauri/crates/phalanx-domain/tests/audit_script.rs',      # the audit script's own falsifying test plants the regression
    'scripts/audit-no-live-paths.ps1'
)

function Test-IsExcluded {
    param([string]$RelPath)
    foreach ($pattern in $excludePaths) {
        if ($RelPath -eq $pattern) { return $true }
        if ($RelPath -like "$pattern/*") { return $true }
    }
    return $false
}

$cwd = (Get-Location).Path
$violations = New-Object System.Collections.Generic.List[string]

foreach ($root in $searchRoots) {
    if (-not (Test-Path $root)) { continue }

    $rootItem = Get-Item $root
    if ($rootItem.PSIsContainer) {
        $files = Get-ChildItem -Path $root -Recurse -File -Include *.rs,*.ts,*.tsx,*.toml,*.js,*.jsx
    } else {
        $files = @($rootItem)
    }

    foreach ($file in $files) {
        # Normalise path: strip CWD prefix, swap backslashes for forward slashes.
        $rel = $file.FullName
        if ($rel.StartsWith($cwd)) {
            $rel = $rel.Substring($cwd.Length).TrimStart('\', '/')
        }
        $rel = $rel.Replace('\', '/')

        if (Test-IsExcluded -RelPath $rel) { continue }

        $content = Get-Content -Raw -LiteralPath $file.FullName -ErrorAction SilentlyContinue
        if ($null -eq $content) { continue }

        foreach ($pattern in $forbiddenPatterns) {
            $regexMatches = [regex]::Matches($content, $pattern)
            if ($regexMatches.Count -gt 0) {
                foreach ($m in $regexMatches) {
                    $violations.Add("${rel}: pattern '$pattern' at offset $($m.Index)")
                }
            }
        }
    }
}

if ($violations.Count -gt 0) {
    Write-Host "COMPL-03 audit FAILED: live-broker code paths detected:" -ForegroundColor Red
    foreach ($v in $violations) { Write-Host "  $v" -ForegroundColor Red }
    Write-Host ""
    Write-Host "If this is a deliberate change, you must:" -ForegroundColor Yellow
    Write-Host "  1. Pass the COMPL-03 release sign-off (LIVE-01..04 reqs)." -ForegroundColor Yellow
    Write-Host "  2. Add the path to the allow-list in this script." -ForegroundColor Yellow
    Write-Host "  3. Document the Compliance + Legal review in .planning/." -ForegroundColor Yellow
    exit 1
}

Write-Host "COMPL-03 audit clean: no live-broker code paths detected." -ForegroundColor Green
exit 0
