use revm::{
    database_interface::Database,
    interpreter::Gas,
    primitives::{Bytes, U256},
};

use crate::rise_revm::transaction::OpTxTr;

/// Stub L1 block info for RISE, which disables all L1/DA/operator fees.
///
/// The full op-revm `L1BlockInfo` fetches fee parameters from a storage contract and
/// applies them during validation and reward distribution. RISE zeroes all of these, so
/// this stub always returns zero for every fee and no-ops every state update.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct L1BlockInfo {
    /// Current L2 block number, used to detect when the info is stale.
    pub l2_block: Option<U256>,
}

impl L1BlockInfo {
    /// Reload from the DB for a new L2 block. No-op on RISE.
    pub(crate) const fn try_fetch<DB: Database>(
        _db: &mut DB,
        l2_block: U256,
    ) -> Result<Self, DB::Error> {
        Ok(Self {
            l2_block: Some(l2_block),
        })
    }

    /// Total L1 cost of the transaction. Always zero on RISE.
    pub(crate) const fn tx_cost_with_tx(&self, _tx: &impl OpTxTr) -> Option<U256> {
        Some(U256::ZERO)
    }

    /// L1 data fee for the enveloped transaction bytes. Always zero on RISE.
    pub(crate) const fn calculate_tx_l1_cost(&self, _enveloped_tx: &Bytes) -> U256 {
        U256::ZERO
    }

    /// Operator fee charge on gas used. Always zero on RISE.
    pub(crate) const fn operator_fee_charge(&self, _enveloped_tx: &Bytes, _gas_used: U256) -> U256 {
        U256::ZERO
    }

    /// Operator fee refund on unspent gas. Always zero on RISE.
    pub(crate) const fn operator_fee_refund(&self, _gas: &Gas) -> U256 {
        U256::ZERO
    }

    /// Clear cached per-tx L1 cost. No-op on RISE.
    pub(crate) const fn clear_tx_l1_cost(&mut self) {}
}
