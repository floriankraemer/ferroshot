# macOS

**This project does not build, test, sign or release Ferroshot for macOS, and it will not pay for it.**

**If you want Ferroshot on macOS, you build it and test it yourself, on your own Mac, with your own Apple Developer account, at your own cost.**

There are no macOS packages, no macOS CI jobs and no macOS support.
A macOS bug does not block a change or a release.

## Decision

Date: 2026-12-29.
Status: accepted.

### Context

- The GitHub-hosted macOS runners often never picked up a job, which left runs red without any fault in the code.
- A signed and notarised app needs a paid Apple Developer account.
- Testing on real hardware needs a Mac.

### Decision

All macOS build and test jobs are removed, and releases carry no macOS package.
The maintainer spends no money on Apple hardware, Apple accounts or macOS runners.

### Consequences

- The macOS code stays in the repository, but nothing checks it any more. Expect it to stop compiling at some point.
- Pull requests that fix the macOS code are welcome if their author has built and tested them on macOS.
- Bringing macOS back into CI or into the releases is not planned.
- Releases published before this decision keep their `.dmg` files.

## Build and test it yourself

You need a Mac with Apple Silicon, macOS 13 or newer, the Xcode command line tools and Rust.

```
cargo test --workspace
make build-osx
```

`make build-osx` writes `ferroshot`, `ferroshot.app` and a dmg to `dist/macos/`.

The app is not signed.
To sign and notarise it, use your own Apple Developer account and Apple's `codesign` and `notarytool`.
An unsigned app that you downloaded from somewhere else needs `xattr -cr ferroshot.app` before Gatekeeper opens it.

The permissions that macOS asks for are listed in [Platforms](platforms.md#macos).
