//! The application's features, one folder per domain. Each module owns its models, handlers,
//! jobs, commands and routes; `src/routes` only mounts each module's routes.

pub mod accounts;
pub mod fraud;
pub mod telegram;
pub mod whales;
