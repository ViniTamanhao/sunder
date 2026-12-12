# Security policy

## Report a vulnerability privately

Use [Report a vulnerability](https://github.com/ViniTamanhao/sunder/security/advisories/new) while signed in to GitHub. You can also open the repository’s [Security tab](https://github.com/ViniTamanhao/sunder/security) and choose **Report a vulnerability**. If the form is unavailable, keep sensitive details private and request a secure contact without disclosing the issue.

Include the revision, platform, minimal reproducer, expected boundary and observed result. Remove credentials and personal data. Please coordinate disclosure with the maintainer. Reserve public issues for ordinary defects and questions.

## Scope

The experimental 0.5.0 alpha is the current review target. There is no production support or backport commitment. Report authorization bypasses, execution of unapproved code in locked mode, unintended host access and violations of documented resource limits.

Trust the host, its dependencies, OS, selected contract and delivery channel. A digest establishes content identity only. Isolate hostile input before parsing or compiling it, including during inspection and lock generation. Guest limits leave native compiler work, process memory and scheduling delays outside their guarantees. Authorized guests can misuse a grant. Earlier effects can survive a later failure. Avoid production and multi-tenant use.
