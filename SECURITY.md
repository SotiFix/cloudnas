# Security policy

CloudNAS is currently pre-alpha. There is no supported production release yet. Do not deploy development builds to store valuable data or expose management services to untrusted networks.

## Reporting vulnerabilities

Contact the SotiFix maintainer through an existing authorized private channel. No dedicated security email or response-time commitment has been established. Do not post credentials, private vulnerability details, exploit material or identifying system information in public issues.

Include the affected commit/version, affected component, reproducible steps using disposable fixtures, impact, and relevant sanitized logs. Avoid testing against real data or systems without authorization.

The maintainer will determine disclosure and remediation arrangements. [Network and security specification](docs/NETWORK-SECURITY.md) and [test strategy](docs/TESTING.md) describe the planned security boundaries. Existing demo authentication is not a production security mechanism.
