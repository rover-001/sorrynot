pub const CAP: usize = 8;

/// Fixed-capacity FIFO ring buffer of 8 `u64` elements.
pub struct RingBuffer {
    pub buf: [u64; 8],
    pub head: usize,
    pub len: usize,
}

impl RingBuffer {
    pub fn new() -> Self {
        Self {
            buf: [0; 8],
            head: 0,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == CAP
    }

    /// Pushes `val` to the back of the buffer. Returns `false` if full.
    pub fn push(&mut self, val: u64) -> bool {
        if self.len >= CAP || self.head >= CAP {
            return false;
        }
        let tail = (self.head + self.len) % CAP;
        self.buf[tail] = val;
        self.len += 1;
        true
    }

    /// Pops the front element, or returns `None` if empty.
    pub fn pop(&mut self) -> Option<u64> {
        if self.len == 0 || self.head >= CAP {
            return None;
        }
        let val = self.buf[self.head];
        self.head = (self.head + 1) % CAP;
        self.len -= 1;
        Some(val)
    }
}

#[cfg(test)]
mod tests {
    use super::{RingBuffer, CAP};

    #[test]
    fn fifo_and_wrap() {
        let mut rb = RingBuffer::new();
        assert!(rb.is_empty());
        for i in 0..CAP as u64 {
            assert!(rb.push(i));
        }
        assert!(rb.is_full());
        assert!(!rb.push(99));
        for i in 0..4u64 {
            assert_eq!(rb.pop(), Some(i));
        }
        for i in 8..12u64 {
            assert!(rb.push(i));
        }
        for i in 4..12u64 {
            assert_eq!(rb.pop(), Some(i));
        }
        assert_eq!(rb.pop(), None);
    }
}
