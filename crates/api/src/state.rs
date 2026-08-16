//! Shared application state.

use std::sync::Arc;

use okpcb_contracts::validators::Validators;
use okpcb_persistence::Repository;

#[derive(Clone)]
pub struct AppState {
    pub repo: Arc<Repository>,
    pub validators: Arc<Validators>,
}

impl AppState {
    pub fn new(repo: Arc<Repository>, validators: Arc<Validators>) -> Self {
        Self { repo, validators }
    }
}
