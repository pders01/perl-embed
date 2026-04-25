//! Pool of Perl interpreters for parallel execution.
//!
//! With MULTIPLICITY: maintains N independent interpreters, one per worker
//! thread. Items are distributed across the pool.
//! Without MULTIPLICITY: falls back to a single interpreter, sequential.

use crate::error::PerlError;
use crate::interpreter::PerlInterp;

type Result<T> = std::result::Result<T, PerlError>;

pub struct PerlPool {
    /// Each interpreter is in a Mutex to satisfy Send/Sync requirements
    /// for thread::scope. In practice each thread locks its own interpreter
    /// so there is no contention.
    interpreters: Vec<std::sync::Mutex<PerlInterp>>,
}

impl PerlPool {
    /// Create a pool with the given number of interpreters.
    /// With MULTIPLICITY: `n` independents. Without: 1, with a warning.
    pub fn new(n: usize) -> Result<Self> {
        let count = if cfg!(perl_multiplicity) {
            n.max(1)
        } else {
            if n > 1 {
                tracing::warn!(
                    "Perl not built with MULTIPLICITY — using single interpreter. \
                     Rebuild Perl with `-Dusemultiplicity` for parallel execution."
                );
            }
            1
        };

        let mut interpreters = Vec::with_capacity(count);
        for _ in 0..count {
            interpreters.push(std::sync::Mutex::new(PerlInterp::new()?));
        }
        Ok(Self { interpreters })
    }

    /// Pool sized to available CPU cores (default 4 if unknown).
    pub fn auto() -> Result<Self> {
        let n = std::thread::available_parallelism()
            .map(|p| p.get())
            .unwrap_or(4);
        Self::new(n)
    }

    pub fn size(&self) -> usize {
        self.interpreters.len()
    }

    pub fn is_parallel(&self) -> bool {
        cfg!(perl_multiplicity) && self.interpreters.len() > 1
    }

    /// Map a function over items, parallel under MULTIPLICITY.
    ///
    /// Returns Vec<std::result::Result<R, E>> in input order. The error
    /// type `E` is the consumer's choice (anyhow::Error, PerlError, etc.).
    #[cfg(perl_multiplicity)]
    pub fn map<T, R, E, F>(&self, items: Vec<T>, f: F) -> Vec<std::result::Result<R, E>>
    where
        T: Send + 'static,
        R: Send + 'static,
        E: Send + 'static,
        F: Fn(&PerlInterp, T) -> std::result::Result<R, E> + Send + Sync + 'static,
    {
        use std::sync::Arc;

        let f = Arc::new(f);
        let pool_size = self.interpreters.len();

        let mut chunks: Vec<Vec<(usize, T)>> = (0..pool_size).map(|_| Vec::new()).collect();
        for (i, item) in items.into_iter().enumerate() {
            chunks[i % pool_size].push((i, item));
        }

        let total: usize = chunks.iter().map(|c| c.len()).sum();
        let mut results: Vec<Option<std::result::Result<R, E>>> = Vec::new();
        results.resize_with(total, || None);

        std::thread::scope(|s| {
            let results_ref = &mut results;
            let mut handles = Vec::new();

            for (interp_idx, chunk) in chunks.into_iter().enumerate() {
                if chunk.is_empty() {
                    continue;
                }
                let f = Arc::clone(&f);
                let interp_mutex = &self.interpreters[interp_idx];

                handles.push(s.spawn(move || {
                    let interp = interp_mutex.lock().unwrap();
                    let mut partial: Vec<(usize, std::result::Result<R, E>)> = Vec::new();
                    for (orig_idx, item) in chunk {
                        partial.push((orig_idx, f(&interp, item)));
                    }
                    partial
                }));
            }

            for handle in handles {
                match handle.join() {
                    Ok(partial) => {
                        for (idx, result) in partial {
                            results_ref[idx] = Some(result);
                        }
                    }
                    Err(e) => std::panic::resume_unwind(e),
                }
            }
        });

        results.into_iter().map(|r| r.unwrap()).collect()
    }

    #[cfg(not(perl_multiplicity))]
    pub fn map<T, R, E, F>(&self, items: Vec<T>, f: F) -> Vec<std::result::Result<R, E>>
    where
        T: 'static,
        R: 'static,
        E: 'static,
        F: Fn(&PerlInterp, T) -> std::result::Result<R, E> + 'static,
    {
        let interp = self.interpreters[0].lock().unwrap();
        items.into_iter().map(|item| f(&interp, item)).collect()
    }
}
