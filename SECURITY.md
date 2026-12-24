# Reporting a security issue

Please keep exploitable details out of public issues, pull requests and screenshots.

If the repository’s **Security** tab offers **Report a vulnerability**, use [GitHub’s private form](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability). Include the Tropical version, operating system, affected boundary, impact and a minimal reproduction using fictional files and provider fixtures.

If private reporting is unavailable, open a public issue requesting a private reporting channel. Give only a general category, such as file access or session sharing. Wait for a private channel before disclosing details. This repository lists no dedicated security email address.

Do not attach credentials, raw provider responses, configuration files, SQLite databases or session exports. If sensitive data has already been exposed, revoke affected credentials through the provider and review account activity.

## Before running Tropical

Check the native sign-in, account billing controls and executable paths. Treat local history as sensitive plaintext. Grant access only to files and providers you trust, and inspect proposed edits before running project code. See [security and data boundaries](docs/security.md) for details about storage, handoffs and recovery.
