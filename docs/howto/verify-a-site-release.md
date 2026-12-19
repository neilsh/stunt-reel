# Verify a site release

The [Pages workflow](../../.github/workflows/pages.yml) attests `SHA256SUMS` and `sbom.cdx.json` on `main` pushes and `main` workflow dispatches ([Pages deploy](../quality-gate.md#pages-deploy)).
Verify a downloaded file's attestation:

```bash
gh attestation verify SHA256SUMS -R neilsh/stunt-reel
```

Name `sbom.cdx.json` in place of `SHA256SUMS` to verify the SBOM.
