# Release pipeline and verification

This document describes the automation configured in [`.github/workflows/ci.yml`](../.github/workflows/ci.yml). A configured workflow is not evidence that a release has run: no release is claimed here as published, signed, or verified.

## Current GitHub Actions pipeline

The `CI` workflow runs for pushes to `main`, `v*` tags, and pull requests. It currently:

- Checks formatting and Clippy, then runs workspace tests on Ubuntu with a real Xvfb/XFCE desktop and FFmpeg. Live relay tests are required in CI; missing desktop or encoder setup fails the job rather than turning the relay tests into passing skips.
- Runs Python SDK tests with `unittest` and TypeScript SDK tests with `npm test`.
- Cross-compiles Windows binaries and the FFI library using the GNU Windows target and MinGW.
- For a `v*` tag, waits for the Linux test and Windows build jobs, rebuilds Linux and Windows binaries, downloads FFmpeg Windows executables, packages Linux and Windows x86-64 ZIP archives, and creates or updates a GitHub Release.

Each archive contains a SHA-256 `checksums.txt`. The release job is configured to keylessly sign each ZIP with Sigstore Cosign and attach a `.sigstore.json` bundle alongside it. The job grants `id-token: write` for the GitHub Actions OIDC identity. The workflow does not currently build macOS packages, publish to a package manager or npm, or create GitHub artifact attestations. A checksum detects changes only when its expected value comes from a trusted source; it does not independently authenticate the publisher.

## Verify a release ZIP

Install [Cosign](https://github.com/sigstore/cosign), set `TAG` to the release tag, then verify each archive against the repository's GitHub Actions workflow identity and GitHub's OIDC issuer:

```sh
TAG=v1.1.0
ASSET="luna-desktop-${TAG}-linux-x86_64.zip"
cosign verify-blob \
  --bundle "${ASSET}.sigstore.json" \
  --certificate-identity "https://github.com/tillietoons-gif/lunadesktop/.github/workflows/ci.yml@refs/tags/${TAG}" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  "${ASSET}"
```

For the Windows archive, use `luna-desktop-${TAG}-windows-x86_64.zip` as `ASSET`. Verify the signature bundle before trusting the archive or its internal checksum file. The workflow is configured to produce these bundles; verify the first published release and its assets before describing that release as successfully signed.

## Provenance attestations

GitHub artifact attestations are not configured in this workflow. They are distinct from Cosign signature bundles: attestations describe build provenance, while a signature bundle verifies a signing identity over the archive. See GitHub's guide, [Using artifact attestations to establish provenance for builds](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations/using-artifact-attestations-to-establish-provenance-for-builds), before adding provenance attestations; verify the expected repository, workflow, ref, and subject digest before relying on them.
