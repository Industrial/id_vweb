# Why we moved our queue to SQLite

For three years our background jobs lived in Redis. It was fast, and it was one more thing to run. This post explains why we moved the queue into the SQLite database the application already uses, what broke on the way, and what we would do differently.

## What we had

Each web process pushed jobs with `LPUSH` and a pool of workers popped them with `BRPOPLPUSH` into a processing list. A reaper moved stale entries back. It worked, but every incident review had a line about the reaper.

## What we built

A single `jobs` table with a status column, claimed by an `UPDATE … RETURNING` in one statement:

```
UPDATE jobs SET status = 'running', claimed_at = now()
WHERE id = (SELECT id FROM jobs WHERE status = 'queued' ORDER BY id LIMIT 1)
RETURNING id, payload;
```

With WAL mode on, readers never block the claiming writer, and a crashed worker's job is found by a plain query on `claimed_at`.

## Numbers

| Measure | Redis | SQLite |
| ------- | ----- | ------ |
| Jobs per second | 9,000 | 4,100 |
| p99 claim latency | 2 ms | 3 ms |
| Services to run | 2 | 1 |

We need about 300 jobs per second at peak, so the lower ceiling does not matter to us.

## What we would do differently

- Measure the peak first; we spent a week on a benchmark we did not need.
- Keep the old queue readable for a release, so a rollback loses nothing.
- Index `(status, id)` from the start.

> The best queue is the one you do not have to page anyone about.

Thanks to [Bob](https://example.org/~bob) for reading a draft.
