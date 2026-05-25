//! Vendored OP-Stack EVM types, stripped down for RISE.
//!
//! The external `op-revm` crate pins `revm = "^38"` which is incompatible with our revm 39
//! upgrade.  We vendor only what RISE needs, updated for the revm 39 API and simplified to
//! remove all L1/DA/operator fee arithmetic (RISE zeroes all of these).

pub(crate) mod api;
pub(crate) mod constants;
pub(crate) mod evm;
pub(crate) mod handler;
pub(crate) mod l1block;
pub(crate) mod precompiles;
pub(crate) mod result;
pub(crate) mod transaction;

pub(crate) use api::{OpBuilder, OpContext};
pub(crate) use evm::OpEvm;
pub(crate) use l1block::L1BlockInfo;
pub(crate) use result::OpHaltReason;
pub(crate) use transaction::{OpTransactionError, abstraction::OpTransaction};
