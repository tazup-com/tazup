# Security Policy

Tazup will one day run on other people's machines. That makes security a
founding obligation, not a feature.

## Status

This project is pre-alpha. Nothing in this repository should yet be run to
provision real compute on a real machine.

## Reporting a vulnerability

Please report security issues privately through GitHub's private vulnerability
reporting for this repository (Security tab → "Report a vulnerability"), rather
than opening a public issue. We will acknowledge, investigate, and disclose
publicly once a fix is available — in keeping with the project's commitment
to never learn or operate in secret, the disclosure itself will be public.

## Ground rules

- The agent must never use more compute, memory, storage, or bandwidth than
  the owner provisioned.
- The agent must never access files, devices, or data outside what the owner
  explicitly granted.
- Leaving the network must always be possible, immediate, and complete.
- No secret training, no hidden data collection, no undisclosed behavior —
  in code or in operation.
