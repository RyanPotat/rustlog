# Configuration

Configuration is stored in a `config.json` file.

Available options:
- `clickhouseUrl` (string): Connection URL for Clickhouse. Note that it should start with the protocol (`http://`)
- `clickhouseDb` (string): Clickhouse database name.
- `clickhouseUsername` (string): Clickhouse username.
- `clickhousePassword` (string): Clickhouse password.
- `clickhouseFlushInterval` (number): Interval (in seconds) of how often messages should be flushed to the database. A lower value means that logs are available sooner at the expensive of higher database load. Defaults to 10.
- `listenAddress` (string): Listening address for the web server. Defaults to `0.0.0.0:8025`.
- `channels` (array of strings): List of channel ids to be logged.
- `clientId` (string): Twitch client id.
- `clientSecret` (string): Twitch client secret.
- `admins` (array of strings): List of usernames who are allowed to use administration commands.
- `optOut` (object of strings: booleans): List of user ids who opted out from being logged.
- `adminAPIKey` (string): API key for admin requests
- `rateLimit` (object, optional): Per-client request limit kept in Redis. Left out, nothing is limited.
  - `redisUrl` (string): Redis connection URL, for example `redis://redis:6379`.
  - `windowSeconds` (number): Length of the counting window. Defaults to 60.
  - `maxRequests` (number): Requests a client may make in one window. Defaults to 60.
  - `banSeconds` (array of numbers): How long a client is banned for its 1st, 2nd, ... offense; the last entry repeats. Defaults to `[3600, 86400, 604800, 2592000]` (1 hour, 1 day, 1 week, 30 days).
  - `strikeMemorySeconds` (number): How long offenses are remembered. Defaults to 2592000 (30 days).
  - `trustCloudflare` (boolean): Read the client address from `CF-Connecting-IP`. Only turn this on when the server can be reached through Cloudflare alone, or anyone can pick their own address. Requests without the header fall back to the connecting address. Defaults to false.
  - `ipv6Prefix` (number): IPv6 clients are grouped by this network size. Defaults to 64.
  - `allowlist` (array of strings): Addresses or CIDR ranges that are never limited.
  - `exemptPaths` (array of strings): Path prefixes that are never limited. Defaults to `["/assets", "/docs", "/openapi.json", "/metrics", "/capabilities"]`.
  - `redisTimeoutMs` (number): How long to wait for Redis before letting a request through. Defaults to 250.

  Requests sending the admin API key in `X-Api-Key` are never limited. If Redis can't be reached, requests are let through.

Example config:
```json
{
  "clickhouseUrl": "http://clickhouse:8123",
  "clickhouseDb": "rustlog",
  "clickhouseUsername": "user",
  "clickhousePassword": "SuperSecretPassword",
  "listenAddress": "0.0.0.0:8025",
  "channels": ["12345"],
  "clientID": "id",
  "clientSecret": "secret",
  "admins": [],
  "optOut": {},
  "adminAPIKey": "verysecurekey"
}
```
