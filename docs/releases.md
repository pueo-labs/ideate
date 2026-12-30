# Ideate releases

[Download 1.0.0](https://github.com/pueo-labs/ideate/releases/tag/v1.0.0) · [Install](../README.md#install-the-latest-release) · [Validation](validation.md) · [Roadmap](../ROADMAP.md)

## 1.0.0

Ideate starts with a question you can answer yourself. Pick a platform, a pair of ingredients, both or neither. Keep a card, pass, undo, or ask the optional Workshop to develop it. The [offline lab](offline-lab.md) suggests directions and experiments without a model.

### Changes since 0.4.0

- The [quick start](../README.md#your-first-idea) uses one pair in a console game, a business app and a hosted service. It separates a raw draw from an illustrated pitch.
- The release tests check that both installers and the download link follow the app version. Each desktop packaging job verifies its installed CLI version and reopens a saved NES card.
- CI uses Rust 1.101.0. The package minimum remains 1.95. Dependabot checks Cargo and GitHub Actions daily. Compatible Cargo maintenance updates are grouped for review. Updates still go through CI.

### Upgrade and replay

Close both programs and rerun the [installer](../README.md#install-the-latest-release). Keep the same profile directory, including any existing `IDEATE_HOME` override. To take a backup of the whole profile, copy that directory while Ideate is closed. An export of likes contains only the saved cards. Run `ideate --version` to confirm the command on your path reports `ideate 1.0.0`.

The generator is unchanged from 0.4.0. Both versions use deck edition 5 and engine 0.1.5. No conversion is required. Save the full receipt for exact replay across future deck changes. Keep model notes with their matching card. Model replies and artwork can vary.

```sh
ideate brief --pair running,gators --kind game --platform nes --seed 42 --format json > running-gators.json
ideate validate --idea running-gators.json
ideate pitch --idea running-gators.json
```

### Distribution and limits

Downloads cover Linux and macOS on x64 and ARM64, plus Windows x64. The CLI and desktop binaries are unsigned. Their checksums detect mismatches with the published files. They share the same distribution channel. Trust in the publisher still matters.

The interface and catalog are in English. Model and artwork downloads are separate. External agents have their own permissions and billing. Platform choices describe project ideas. Building the generator for phone targets does not produce a native phone app. See [remaining work](../ROADMAP.md#issue-review-for-10).

## Release checklist

1. Update the package version, lockfile, both installer URLs, README, roadmap and release notes. Change deck identities only when the data or replay semantics change.
2. Run the [local checks](validation.md#reproduce). Test a fresh profile and reopen earlier receipts. Review dependency advisories and unresolved warnings.
3. Confirm the release commit is the current main head and its [CI run](https://github.com/pueo-labs/ideate/actions/workflows/ci.yml) passed all five platform jobs and coverage.
4. Download artifacts from that run. Verify the ten SHA-256 files against the binaries. Include the two installer scripts from the same commit. Test the staged install in a temporary directory.
5. Stage a draft release at that commit. Compare every uploaded file with its local digest before publishing. After publishing, check the latest tag, all 22 assets and the installed version. Update the issues with evidence and leave unverified work open.
