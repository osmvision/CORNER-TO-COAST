# Security policy

## Reporting a vulnerability

Please report security issues privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**. Do not open a public issue for anything that could put players or the server at risk.

Include what you found, how to reproduce it, and what an attacker could do with it. You will get an answer within a week. Once a fix ships, you can be credited in the release notes if you wish.

## Scope

- The game server and its routes (`crates/server`, server functions in `crates/app`)
- Game rules that let a player act for another player or break the shared world (`crates/engine`)
- Secrets or personal data exposed by the repository or the deployed site

Out of scope: denial of service by sheer traffic volume, social engineering, and reports produced only by automated scanners without a working example.

## Supported versions

Only the current `main` branch and the deployed game are supported.

## What the server already does

- Strict security headers on every response (Content-Security-Policy, HSTS, X-Frame-Options, nosniff, Referrer-Policy, Permissions-Policy)
- Per-IP rate limiting and a 16 KB request body limit
- Input checks on every server function (player ids, names, cities)
- Weekly dependency advisory checks (`cargo audit`) and secret scanning (gitleaks) in CI
