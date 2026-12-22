//! A semaphore whose size can change while it is in use.

use std::sync::Mutex;

use tokio::sync::{AcquireError, Semaphore, SemaphorePermit};

pub(super) struct Limiter {
    sem: Semaphore,
    size: Mutex<Size>,
}

struct Size {
    limit: usize,
    /// Permits still in use that must disappear when returned.
    excess: usize,
}

pub(super) struct Permit<'a> {
    permit: Option<SemaphorePermit<'a>>,
    limiter: &'a Limiter,
}

impl Limiter {
    pub fn new(limit: usize) -> Self {
        Self {
            sem: Semaphore::new(limit),
            size: Mutex::new(Size { limit, excess: 0 }),
        }
    }

    pub fn limit(&self) -> usize {
        self.size.lock().unwrap().limit
    }

    /// Raising the limit starts waiting work at once. Lowering it lets running
    /// work finish.
    pub fn set_limit(&self, limit: usize) {
        let mut size = self.size.lock().unwrap();
        if limit > size.limit {
            let added = limit - size.limit;
            let kept = added.min(size.excess);
            size.excess -= kept;
            self.sem.add_permits(added - kept);
        } else {
            let removed = size.limit - limit;
            size.excess += removed - self.sem.forget_permits(removed);
        }
        size.limit = limit;
    }

    /// Waiters are served in the order they arrived.
    pub async fn acquire(&self) -> Result<Permit<'_>, AcquireError> {
        let permit = self.sem.acquire().await?;
        Ok(Permit {
            permit: Some(permit),
            limiter: self,
        })
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let mut size = self.limiter.size.lock().unwrap();
        let Some(permit) = self.permit.take() else {
            return;
        };
        if size.excess > 0 {
            size.excess -= 1;
            permit.forget();
        }
        // Otherwise the permit is returned as it drops.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn limit_can_change_while_permits_are_held() {
        let limiter = Limiter::new(2);
        let a = limiter.acquire().await.unwrap();
        let b = limiter.acquire().await.unwrap();
        limiter.set_limit(1);
        drop(a);
        assert_eq!(limiter.sem.available_permits(), 0);
        limiter.set_limit(3);
        assert_eq!(limiter.sem.available_permits(), 2);
        drop(b);
        assert_eq!(limiter.sem.available_permits(), 3);
        limiter.set_limit(1);
        assert_eq!(limiter.sem.available_permits(), 1);
    }
}
