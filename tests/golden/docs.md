# Struct Retry

[Source](https://docs.example.org/backoffkit/src/backoffkit/policy.rs.html#12-40)

```
pub struct Retry { /* private fields */ }
```

An exponential backoff policy: the delay before attempt `n` is `base * 2^n`, capped at `max`, with optional full jitter.

## Examples

```
use backoffkit::policy::Retry;
use std::time::Duration;

let policy = Retry::new(Duration::from_millis(100), Duration::from_secs(5));
assert_eq!(policy.delay(0), Duration::from_millis(100));
assert_eq!(policy.delay(10), Duration::from_secs(5));
```

## Implementations

### impl [Retry](https://docs.example.org/backoffkit/policy/struct.Retry.html)

#### pub fn new(base: Duration, max: Duration) -> Self

A policy that starts at `base` and never waits longer than `max`.

#### pub fn with\_jitter(self, on: bool) -> Self

Full jitter: each delay is drawn uniformly from zero to the computed delay.

#### pub fn delay(&self, attempt: u32) -> Duration

The delay before `attempt` (zero-based). Saturates instead of overflowing.

##### Panics

Never.

## Trait Implementations

### impl Clone for Retry

### impl Debug for Retry
