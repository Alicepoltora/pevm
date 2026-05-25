use revm::context_interface::result::HaltReason;

/// Optimism halt reason.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum OpHaltReason {
    /// Base Ethereum halt reason.
    Base(HaltReason),
    /// Deposit transaction failed to execute.
    FailedDeposit,
}

impl From<HaltReason> for OpHaltReason {
    fn from(value: HaltReason) -> Self {
        Self::Base(value)
    }
}
