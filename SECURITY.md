# Security policy

0.5.0 is the current experimental review target. There is no supported production line or backport commitment. Treat authorization bypass, unapproved execution, privilege exposure and failures of documented bounds as security concerns. Use ordinary issues for non-sensitive defects.

No private reporting channel has been confirmed. Before public release a maintainer must enable and test private vulnerability reporting and document how to reach it. Until then, withhold sensitive details and request private contact without disclosing the issue publicly. In private, include revision, platform, minimal inputs, expected boundary and observed effect. Redact sensitive data.

Trust the host, its dependencies, OS, selected contract and its delivery. A hash gives content identity only. Protect all preparation, including inspection and lock generation, with an external process boundary for hostile inputs. Native compiler costs, scheduling delays, metadata allocations, side channels and misuse by an authorized guest remain risks. A path to a grant is a possible influence. Effects may precede failure. This alpha is unsuitable for production multi-tenant hosting.
