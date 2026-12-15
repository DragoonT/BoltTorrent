# Security policy

BoltTorrent's main promise is that Air's traffic leaves only through the adapter you chose. A way to
make any of it go elsewhere is a security problem, and so is anything that exposes the Web UI,
the local API, your files or your tracker keys.

## Reporting a vulnerability

Please **do not open a public issue**. Report it privately through GitHub:
**Security → Report a vulnerability** on this repository (a private security advisory).

<!-- If private vulnerability reporting is not switched on for the repository, replace the line
above with a contact address before publishing. -->

Include what you can of:

- the BoltTorrent version and Windows version;
- the network (Air or Intake) and the settings involved (adapter, proxy, Web UI, API);
- steps to reproduce, and what leaves where (a packet capture or the log helps).

You will get an answer within 7 days. A fix is released as soon as it is ready, and you are
credited in the release notes unless you prefer not to be.

## In scope

- Air traffic (trackers, peers, DNS, DHT, uTP, magnet and `.torrent` links) leaving through anything
  but the adapter, or continuing after the adapter is gone
- Air writing to the files it seeds
- The Web UI and WebAPI: authentication, CSRF, `Host` checks, HTTPS, the ban after failed logins
- The local HTTP API and the player server (`127.0.0.1` only, the random token, `Origin` and `Host`
  checks)
- Personal tracker keys showing in the window, the log or the API
- The embedded tracker, the lock screen, the encrypted e-mail password

## Out of scope

- Traffic of Intake, which uses the regular network by design (unless a proxy is set and something
  goes around it: that is in scope)
- Problems of the VPN itself, Windows' routing or a router's port forwarding
- Search plugins: they are third-party Python code you install yourself and run with your rights

## Supported versions

Only the latest release gets security fixes.
