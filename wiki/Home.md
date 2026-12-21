# SigmaOS-dnf

Universal DNF wrapper for SigmaOS. Delegates to the system's dnf/yum while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Reads /etc/os-release to select the correct Fedora / RHEL / CentOS mirrors.

## Overview

`SigmaOS-dnf` — Universal DNF wrapper for SigmaOS. Delegates to the system's dnf/yum while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Reads /etc/os-release to select the correct Fedora / RHEL / CentOS mirrors. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
