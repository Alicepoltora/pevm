use revm::primitives::B256;

/// Deposit transaction type byte.
pub(crate) const DEPOSIT_TRANSACTION_TYPE: u8 = 0x7E;

/// Parts of a deposit transaction not present in normal transactions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DepositTransactionParts {
    /// Source hash of the deposit transaction.
    pub source_hash: B256,
    /// Minted ETH amount for the sender (from L1 bridge).
    pub mint: Option<u128>,
    /// Whether this is a system transaction (pre-Regolith only).
    pub is_system_transaction: bool,
}

impl DepositTransactionParts {
    /// Create deposit parts.
    pub const fn new(source_hash: B256, mint: Option<u128>, is_system_transaction: bool) -> Self {
        Self {
            source_hash,
            mint,
            is_system_transaction,
        }
    }
}
