# SigmaOS dnf Wrapper

> Part of [SigmaOS](https://github.com/AaryanSinghChauhan09) — a modular, rolling-release operating system.

## Overview

SigmaOS-compatible wrapper for the Fedora dnf package manager. Delegates to the system's dnf while tracking installations in the SigmaOS solver database.

## Usage

```bash
# Install a package
sigmaos-dnf install <package>

# Remove a package
sigmaos-dnf remove <package>

# Search for a package
sigmaos-dnf search <query>

# Update system
sigmaos-dnf update

# Show package info
sigmaos-dnf info <package>

# List installed packages
sigmaos-dnf list [query]

# Check system consistency
sigmaos-dnf check [package]

# List package files
sigmaos-dnf files <package>

# Clean package cache
sigmaos-dnf clean

# Upgrade system
sigmaos-dnf upgrade

# Remove unused dependencies
sigmaos-dnf autoremove

# Show transaction history
sigmaos-dnf history
```

## Component Metadata

- `kind`: package_manager
- `format`: source
- `tier`: 1
- `stability`: active

## See Also

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — Main ISO build and installer
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — Declarative system configuration
- [SigmaOS-pkg-solver](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-solver) — Package solver
