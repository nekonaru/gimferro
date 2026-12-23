# Security Policy

GimFerro is a local, offline desktop app. Your collection data never leaves your PC.

## Supported versions

| Version | Supported |
|---------|-----------|
| 0.1.x | Yes |

## Reporting a vulnerability

Use GitHub private vulnerability reporting:

https://github.com/nekonaru/gimferro/security/advisories/new

Please do not open a public issue for a security problem.

Include:

- The GimFerro version (Pengaturan, Tentang).
- What happens and why it matters.
- Steps to reproduce, or a minimal file that triggers it. Remove personal data from any workbook or database you attach.
- Your Windows version.

## Scope

In scope:

- The GimFerro desktop application in this repository.
- Its Rust crates and the Svelte interface.
- The import and export of untrusted `.xlsx`, `.csv` and `.db` files.

Out of scope:

- Issues that require an already compromised machine or an unlocked PC.
- Vulnerabilities in Windows, WebView2 or third-party services.
- Social engineering.

## What to expect

This is a single-maintainer project. Reports are acknowledged on a best-effort basis, usually within a week, and a fix is published as a new release when it is ready. Please give the fix time to ship before disclosing the details publicly.
