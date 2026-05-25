use core::fmt::Display;
use revm::context_interface::result::{EVMError, InvalidTransaction};
use revm::context_interface::transaction::TransactionError;

/// Optimism transaction validation error.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OpTransactionError {
    /// Base Ethereum transaction error.
    Base(InvalidTransaction),
    /// System transactions are not supported post-Regolith.
    DepositSystemTxPostRegolith,
    /// A deposit halted post-Regolith — bubbles up as `FailedDeposit`.
    HaltedDepositPostRegolith,
    /// Non-deposit transaction is missing its enveloped bytes.
    MissingEnvelopedTx,
}

impl TransactionError for OpTransactionError {}

impl Display for OpTransactionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Base(e) => e.fmt(f),
            Self::DepositSystemTxPostRegolith => {
                f.write_str("deposit system transactions post regolith hardfork are not supported")
            }
            Self::HaltedDepositPostRegolith => {
                f.write_str("deposit transaction halted post-regolith; error will be bubbled up to main return handler")
            }
            Self::MissingEnvelopedTx => {
                f.write_str("missing enveloped transaction bytes for non-deposit transaction")
            }
        }
    }
}

impl core::error::Error for OpTransactionError {}

impl From<InvalidTransaction> for OpTransactionError {
    fn from(value: InvalidTransaction) -> Self {
        Self::Base(value)
    }
}

impl<DBError> From<OpTransactionError> for EVMError<DBError, OpTransactionError> {
    fn from(value: OpTransactionError) -> Self {
        Self::Transaction(value)
    }
}
