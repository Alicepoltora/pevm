use crate::rise_revm::{
    OpHaltReason,
    evm::OpEvm,
    handler::OpHandler,
    l1block::L1BlockInfo,
    precompiles::OpPrecompiles,
    transaction::{OpTransaction, OpTransactionError, OpTxTr},
};
use revm::{
    Context, ExecuteEvm, Journal,
    context::{BlockEnv, CfgEnv, ContextSetters, TxEnv},
    context_interface::{
        Block, Cfg, ContextTr, Database, JournalTr,
        result::{EVMError, ExecResultAndState, ExecutionResult},
    },
    handler::{EthFrame, Handler, PrecompileProvider, instructions::EthInstructions},
    interpreter::{InterpreterResult, interpreter::EthInterpreter},
    primitives::hardfork::SpecId,
    state::EvmState,
};

/// Alias for an OP execution error.
pub(crate) type OpError<CTX> =
    EVMError<<<CTX as ContextTr>::Db as Database>::Error, OpTransactionError>;

/// The default OP context type: mainnet context + `OpTransaction` + `L1BlockInfo` chain.
pub(crate) type OpContext<DB> =
    Context<BlockEnv, OpTransaction<TxEnv>, CfgEnv<SpecId>, DB, Journal<DB>, L1BlockInfo>;

/// Marker trait for OP-capable EVM contexts.
///
/// Satisfied by any [`ContextTr`] whose Tx, Cfg, and Chain types match the OP Stack requirements.
pub trait OpContextTr:
    ContextTr<
        Journal: JournalTr<State = EvmState>,
        Tx: OpTxTr,
        Cfg: Cfg<Spec = SpecId>,
        Chain = L1BlockInfo,
    >
{
}

impl<T> OpContextTr for T where
    T: ContextTr<
            Journal: JournalTr<State = EvmState>,
            Tx: OpTxTr,
            Cfg: Cfg<Spec = SpecId>,
            Chain = L1BlockInfo,
        >
{
}

/// Builder trait that creates an [`OpEvm`] from a context.
pub(crate) trait OpBuilder: Sized {
    type Context;

    fn build_op(
        self,
    ) -> OpEvm<Self::Context, (), EthInstructions<EthInterpreter, Self::Context>, OpPrecompiles>;
}

impl<BLOCK, TX, CFG, DB, JOURNAL> OpBuilder for Context<BLOCK, TX, CFG, DB, JOURNAL, L1BlockInfo>
where
    BLOCK: Block,
    TX: OpTxTr,
    CFG: Cfg<Spec = SpecId>,
    DB: Database,
    JOURNAL: JournalTr<Database = DB, State = EvmState>,
{
    type Context = Self;

    fn build_op(
        self,
    ) -> OpEvm<Self::Context, (), EthInstructions<EthInterpreter, Self::Context>, OpPrecompiles>
    {
        OpEvm::new(self, ())
    }
}

/// [`ExecuteEvm`] implementation for [`OpEvm`].
///
/// Routes `transact_one` through [`OpHandler`] so deposits, L1 fees, and `FailedDeposit`
/// handling are applied correctly.
impl<CTX, INSP, PRECOMPILE> ExecuteEvm
    for OpEvm<CTX, INSP, EthInstructions<EthInterpreter, CTX>, PRECOMPILE>
where
    CTX: OpContextTr + ContextSetters,
    PRECOMPILE: PrecompileProvider<CTX, Output = InterpreterResult>,
{
    type Tx = <CTX as ContextTr>::Tx;
    type Block = <CTX as ContextTr>::Block;
    type State = EvmState;
    type Error = OpError<CTX>;
    type ExecutionResult = ExecutionResult<OpHaltReason>;

    fn set_block(&mut self, block: Self::Block) {
        self.0.ctx.set_block(block);
    }

    fn transact_one(&mut self, tx: Self::Tx) -> Result<Self::ExecutionResult, Self::Error> {
        self.0.ctx.set_tx(tx);
        let mut h = OpHandler::<_, _, EthFrame<EthInterpreter>>::new();
        h.run(self)
    }

    fn finalize(&mut self) -> Self::State {
        self.0.ctx.journal_mut().finalize()
    }

    fn replay(
        &mut self,
    ) -> Result<ExecResultAndState<Self::ExecutionResult, Self::State>, Self::Error> {
        let mut h = OpHandler::<_, _, EthFrame<EthInterpreter>>::new();
        h.run(self).map(|result| {
            let state = self.finalize();
            ExecResultAndState::new(result, state)
        })
    }
}
