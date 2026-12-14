# Security policy

## Supported versions

| Version | Supported |
|---|---|
| 1.0.x | Yes |
| < 1.0 | No |

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

Use GitHub's private vulnerability reporting:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.
3. Include the app version, operating system, steps to reproduce and any
   relevant logs with secrets removed.

If GitHub private reporting is unavailable, open an issue that only says a
security report is available, without exploit details, and the maintainer will
arrange a private channel.

## Security model

- The app is local-first. It does not run a server or listen on a port.
- Remote support is opt-in. Sunshine is started only after an explicit user
  action and is stopped on a normal app exit.
- The Sunshine web manager listens on port `47990`. The app calls it over
  `https://localhost:47990`, and the generated credentials are stored in
  `settings.json` with mode `600` on Unix and are never sent anywhere by this
  app. Sunshine may bind the port on all network interfaces, so **never
  forward `47990`** to the Internet. Set `origin_web_ui_allowed = pc` in
  `sunshine.conf` to restrict web access to localhost, or block the port in
  your firewall on untrusted networks.
- Pairing approval uses Sunshine's local API. The app does not auto-approve
  unknown clients; the user must enter the PIN shown by Moonlight.
- Windows admin elevation uses UAC. Linux elevation uses Polkit / `pkexec`.
  The app never runs `sudo` silently.
- Sunshine, Moonlight and Tailscale are separate programs. Security issues in
  those projects should be reported to their maintainers as well.

## Data handled

The app reads hardware, system logs, file names and disk usage locally. Scan
data is saved in a local SQLite database and persisted notifications are saved
as local JSON. No telemetry or scan data is uploaded.

Network endpoints used by the app are listed in the README. They are limited to
GitHub (update check and Sunshine download), `api.ipify.org` (public IP display),
Flathub (optional Moonlight install), the system package repository (optional
Tailscale install) and links opened by the user.

## Secrets in reports

Remove hostnames, usernames, IP addresses, Tailscale keys, Sunshine passwords
and any file paths you consider private before posting logs publicly.
