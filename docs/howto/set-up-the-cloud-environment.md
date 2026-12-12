# Set up the cloud environment

The cloud environment, its variables and what its key pair can read are described in [Cloud sessions](../cloud-sessions.md#the-cloud-environment); this page makes the token, fills in the setup script and rotates the token.

## The read token

In the Cloudflare dashboard, R2, Manage API tokens, create an API token with **Object Read only** permission on `stunt-reel-internal-assets` alone (**Object Read & Write** once the bucket is locked, [below](#write-access-and-the-bucket-lock)), and keep its Access Key ID, Secret Access Key and the account id.
`fetch` signs S3 requests to `<account_id>.r2.cloudflarestorage.com` with that pair (`curl --aws-sigv4`, the pair on standard input, never on argv).
Set `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY` in the cloud environment.

## The setup script

The setup script does not start in the checkout, so it looks for it:

```bash
set -euo pipefail
lock=$(find / -maxdepth 4 -path /proc -prune -o -path '*/stunt-reel/mise.lock' -print -quit)
[ -n "$lock" ] || { echo "setup: no stunt-reel checkout found" >&2; exit 1; }
setup=${lock%/mise.lock}/.claude/cloud-setup.sh
[ -f "$setup" ] || { echo "setup: this branch predates .claude/cloud-setup.sh; rebase on main" >&2; exit 1; }
bash "$setup" --cloud
```

A branch older than the cloud setup fails the setup script rather than starting without mise: the hook runs through `mise`, so a session without it would fail every hook and tell Claude nothing.
A failed setup script should also keep that environment out of the cache (unverified).

## Write access and the bucket lock

[ADR 0071](../adr/0071-cloud-sessions-upload-to-a-locked-bucket.md) (proposed) lets a cloud session upload with `mise run cloud-assets -- put <names>`.
Lock the bucket first: in the Cloudflare dashboard, R2, `stunt-reel-internal-assets`, Settings, Bucket lock rules, add a rule with indefinite retention for the prefix `v2/`, and one for the full key of each `v1/` archive in `manifests/cloud-assets.toml` (`corpus-stisldem` and `corpus-freeflight` today), leaving the handbook kit's `v1/playone-dist-*.zip` (pinned in `manifests/public-assets.toml`) unlocked.
Then give the token **Object Read & Write** on `stunt-reel-internal-assets` alone, or make such a token and replace the two key variables.
A `put` over a locked key should then fail and a `put` of a new key succeed (unverified).

## Without the key pair: a Bearer network secret (unverified)

To keep the token out of the session, leave `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY` unset and add a network secret instead: type **Bearer**, allowed website `api.cloudflare.com`, header `Authorization`, prefix `Bearer`, the token value as value.
`fetch` then reads R2's REST API on that host, and the proxy adds the token as each request leaves the session; anything in a session can still use it through the proxy.
R2's REST API refuses bucket-scoped tokens, so this token needs **Admin Read only**, which reads every bucket in the account; recheck that the account holds only `stunt-reel-internal-assets` before adding a bucket.
A REST read with such a token returned the pinned bytes from the primary machine, but no cloud session has fetched this way yet.

## Rotating the token

Rotate on any sighting of the secret in a log, transcript or commit: create a new token as above, replace the two key variables (or the network secret: delete it and add it again) in the cloud environment, then delete the old token in the dashboard.
