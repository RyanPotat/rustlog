# Deploying

Every push to `master` builds the Docker image, publishes it to
`ghcr.io/ryanpotat/rustlog` and, once set up, deploys it: the `deploy` job in
`.github/workflows/docker-publish.yml` connects to the server over SSH, pulls
that exact image and restarts the `rustlog` Compose service. The job can also be
started by hand from the Actions tab (**Docker** → **Run workflow**).

## Server

1. Put [`deploy/docker-compose.yml`](../deploy/docker-compose.yml) in a folder on
   the server, for example `/opt/rustlog`, next to `config.json`. If ClickHouse
   runs elsewhere, point `clickhouseUrl` at it.
2. In `config.json`, set `"listenAddress": "0.0.0.0:8025"` and add the rate limit:

   ```json
   "rateLimit": {
     "redisUrl": "redis://redis:6379",
     "trustCloudflare": true
   }
   ```

   The defaults allow 60 requests a minute and then ban for 1 hour, 1 day,
   1 week and 30 days on each further offense. See [CONFIG.md](CONFIG.md) for every
   option. A frontend page view costs about 4 requests (channels, available
   logs, the latest month, the page), plus one for each older month opened.

   Requests from Cloudflare Workers all arrive from `2a06:98c0:3600::103`, so
   every Worker that calls rustlog shares one limit. Adding that address to
   `allowlist` lets them all through, anyone's Worker included, so only do it
   if a Worker of yours needs it.
3. Make sure rustlog is only reachable through Cloudflare. `trustCloudflare`
   believes the `CF-Connecting-IP` header, so anyone reaching the port directly
   can pick their own address. The compose file binds the port to `127.0.0.1`;
   reach it with a Cloudflare Tunnel or a local nginx, or, when Cloudflare
   connects to the server directly, firewall the public port to
   [Cloudflare's ranges](https://www.cloudflare.com/ips/).
4. Create a deploy user that may run `docker` (in the `docker` group) and give it
   the folder. Make an SSH key pair just for deploys:

   ```sh
   ssh-keygen -t ed25519 -N '' -C rustlog-deploy -f rustlog-deploy
   ```

   Add `rustlog-deploy.pub` to that user's `~/.ssh/authorized_keys`.
5. Start it once by hand: `docker compose up -d`.

## GitHub

In the repository settings, under **Secrets and variables → Actions**:

| Kind     | Name                 | Value                                                                  |
| -------- | -------------------- | ---------------------------------------------------------------------- |
| Secret   | `DEPLOY_HOST`        | Server address for SSH                                                 |
| Secret   | `DEPLOY_USER`        | The deploy user                                                        |
| Secret   | `DEPLOY_SSH_KEY`     | Contents of `rustlog-deploy` (the private key)                         |
| Secret   | `DEPLOY_KNOWN_HOSTS` | Output of `ssh-keyscan -p <port> <host>`, checked against the server   |
| Variable | `DEPLOY_PATH`        | The folder holding `docker-compose.yml`, for example `/opt/rustlog`    |
| Variable | `DEPLOY_ENABLED`     | `true` to turn deploys on                                              |
| Variable | `DEPLOY_PORT`        | SSH port, if not 22                                                    |
| Variable | `DEPLOY_SERVICE`     | Compose service to restart, if not `rustlog`                           |
| Variable | `DEPLOY_HEALTH_URL`  | Checked after the restart, for example `https://logs.potat.app/capabilities` |

The host is a secret so the server's address, which Cloudflare hides, doesn't
show in the workflow logs. The job runs in the `production` environment, where
required reviewers can be added to approve each deploy.

If the package on ghcr.io is private, the job logs the server into the registry
with its own short-lived token for the pull and logs out afterwards.

## Checking the limit

```sh
for i in $(seq 70); do curl -s -o /dev/null -w '%{http_code} ' https://logs.potat.app/channels; done
```

The answers turn into `429` with a `Retry-After` header after 60. That bans the
machine you run it from for an hour. To lift one client's ban and offenses (IPv6
clients are stored by network, such as `2001:db8:1:2::/64`):

```sh
docker compose exec -T redis redis-cli del 'rustlog:ratelimit:{203.0.113.5}:ban' 'rustlog:ratelimit:{203.0.113.5}:strikes'
```

Bans are logged by rustlog as `Banned <address> for <seconds>s (offense <n>)`.
