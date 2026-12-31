/// Token bucket rate limiter with integer timestamps and rates.
pub struct TokenBucket {
    pub tokens: u64,
    pub capacity: u64,
    pub rate_per_sec: u64,
    pub last_ts: u64,
}

impl TokenBucket {
    pub fn new(capacity: u64, rate_per_sec: u64, now: u64) -> Self {
        Self {
            tokens: capacity,
            capacity,
            rate_per_sec,
            last_ts: now,
        }
    }

    /// Refills tokens based on elapsed time since `last_ts`, clamped to `capacity`.
    /// Monotonic: if `now < last_ts`, does nothing (does not move `last_ts` backward).
    pub fn refill(&mut self, now: u64) {
        if now <= self.last_ts {
            return;
        }
        let elapsed = now - self.last_ts;
        let added = match elapsed.checked_mul(self.rate_per_sec) {
            Some(v) => v,
            None => u64::MAX,
        };
        let next = self.tokens.saturating_add(added);
        self.tokens = if next > self.capacity { self.capacity } else { next };
        self.last_ts = now;
    }

    /// Refills to `now` and consumes `cost` tokens if available.
    pub fn try_consume(&mut self, cost: u64, now: u64) -> bool {
        self.refill(now);
        if self.tokens >= cost {
            self.tokens -= cost;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TokenBucket;

    #[test]
    fn basics() {
        let mut tb = TokenBucket::new(10, 2, 100);
        assert!(tb.try_consume(6, 100));
        assert_eq!(tb.tokens, 4);
        assert!(!tb.try_consume(5, 100));
        tb.refill(102);
        assert_eq!(tb.tokens, 8);
        tb.refill(200);
        assert_eq!(tb.tokens, 10);
        // Backward clock does not lose tokens or rewind last_ts
        tb.refill(50);
        assert_eq!(tb.tokens, 10);
        assert_eq!(tb.last_ts, 200);
    }
}
