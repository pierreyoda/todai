//! A fake of the GitHub CLI's tokens, for tests: see `crate::testing` for a fake GitHub.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::TokenSource;
use crate::integrations::IntegrationProblem;

/// Gives `t1`, `t2`... each time it's asked.
#[derive(Default)]
pub struct FakeTokens {
    asked: AtomicUsize,
    /// The only account it knows, spelled this way, if set.
    account: Option<String>,
}

impl TokenSource for FakeTokens {
    async fn token(&self, login: &str) -> Result<String, IntegrationProblem> {
        if self
            .account
            .as_ref()
            .is_some_and(|account| account != login)
        {
            return Err(IntegrationProblem::SignedOut {
                login: login.into(),
            });
        }
        let asked = self.asked.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(format!("t{asked}"))
    }
}

impl FakeTokens {
    /// Only gives those of `account`, as the GitHub CLI: it tells uppercase letters apart.
    pub fn of(account: &str) -> Self {
        Self {
            account: Some(account.into()),
            ..Self::default()
        }
    }

    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}
