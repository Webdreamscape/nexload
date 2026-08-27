# Security Policy

## Supported Versions

The following versions of Nexload are currently supported with security updates:

| Version | Supported          |
|---------|--------------------|
| 0.x.x   | :white_check_mark: |

As the project is in early development, all releases receive security updates.

## Reporting a Vulnerability

We take security vulnerabilities seriously. If you discover a security issue, please report it responsibly.

### How to Report

**Please do NOT report security vulnerabilities through public GitHub issues.**

Instead, report vulnerabilities by:

1. **Email**: Send details to [security contact email]
2. **GitHub Security Advisories**: Use [GitHub's private vulnerability reporting](https://github.com/Webdreamscape/nexload/security/advisories/new)

### What to Include

Please include the following information:

- Type of vulnerability (e.g., buffer overflow, SQL injection, XSS)
- Location of the affected source code (file path, line numbers)
- Step-by-step instructions to reproduce the issue
- Proof-of-concept or exploit code (if possible)
- Impact assessment and potential attack scenarios
- Any suggested fixes or mitigations

### Response Timeline

| Action | Timeline |
|--------|----------|
| Initial acknowledgment | Within 48 hours |
| Status update | Within 7 days |
| Vulnerability assessment | Within 14 days |
| Patch release (critical) | Within 30 days |
| Patch release (non-critical) | Within 90 days |

### What to Expect

1. **Acknowledgment**: We'll confirm receipt of your report within 48 hours
2. **Assessment**: We'll evaluate the vulnerability and determine its severity
3. **Communication**: We'll keep you informed of our progress
4. **Resolution**: We'll work on a fix and coordinate disclosure
5. **Credit**: With your permission, we'll acknowledge your contribution

## Security Considerations

### Download Safety

Nexload implements several security measures for safe downloading:

- **URL Validation**: All URLs are validated before downloading
- **Path Traversal Prevention**: Downloaded filenames are sanitized to prevent directory traversal attacks
- **Checksum Verification**: Support for verifying file integrity via checksums
- **Secure Temporary Files**: Temporary download chunks use secure file handling

### Data Storage

- **Local Storage**: All data is stored locally on the user's machine
- **No Telemetry**: Nexload does not collect or transmit user data
- **Secure Database**: SQLite database uses appropriate file permissions

### Network Security

- **HTTPS Preferred**: HTTPS connections are preferred when available
- **Certificate Validation**: SSL/TLS certificates are validated
- **No Credential Storage**: Nexload does not store user credentials

### Code Security

- **Memory Safety**: Core engine written in Rust for memory safety
- **Dependency Auditing**: Regular audits of dependencies for vulnerabilities
- **Input Sanitization**: All user inputs are sanitized and validated

## Security Best Practices for Users

### General Recommendations

1. **Download from trusted sources**: Only download files from websites you trust
2. **Verify checksums**: When available, verify file checksums after download
3. **Keep Nexload updated**: Always use the latest version
4. **Review permissions**: Be cautious of files requesting unusual permissions

### File Safety

1. **Scan downloads**: Use antivirus software to scan downloaded files
2. **Check file extensions**: Be wary of files with double extensions (e.g., `file.pdf.exe`)
3. **Verify sources**: Confirm download URLs match the intended source

## Vulnerability Disclosure Policy

### Responsible Disclosure

We follow responsible disclosure practices:

1. **Private Reporting**: Vulnerabilities should be reported privately first
2. **Coordination**: We'll coordinate with reporters on disclosure timing
3. **Credit**: Reporters will be credited (unless they prefer anonymity)
4. **No Legal Action**: We won't pursue legal action against good-faith reporters

### Public Disclosure

- Critical vulnerabilities: Disclosed after patch is available
- Non-critical vulnerabilities: May be disclosed in release notes
- Coordinated timing: We'll agree on disclosure date with reporter

## Security Updates

### Receiving Updates

- **GitHub Releases**: Monitor releases for security patches
- **Security Advisories**: Watch the repository for security advisories
- **Changelog**: Review CHANGELOG.md for security-related changes

### Update Process

1. Download the latest release from official sources
2. Verify the release checksum (when provided)
3. Follow the standard installation/update process
4. Review the changelog for any breaking changes

## Scope

### In Scope

- Nexload application code
- Official Nexload releases
- Default configuration vulnerabilities
- Dependencies bundled with Nexload

### Out of Scope

- Third-party plugins or extensions (not officially maintained)
- Vulnerabilities in user-modified code
- Social engineering attacks
- Physical attacks on user systems
- Vulnerabilities already known or reported

## Security Hall of Fame

We recognize security researchers who help improve Nexload's security:

*No entries yet — be the first!*

## Contact

For security concerns, contact:

- **GitHub Security Advisories**: [Report a vulnerability](https://github.com/Webdreamscape/nexload/security/advisories/new)
- **General Security Questions**: Open a GitHub discussion

---

Thank you for helping keep Nexload and its users safe!
