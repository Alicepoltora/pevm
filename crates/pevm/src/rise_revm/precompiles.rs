use revm::{
    context::Cfg,
    context_interface::ContextTr,
    handler::{EthPrecompiles, PrecompileProvider},
    interpreter::{CallInputs, InterpreterResult},
    precompile::{
        self, EthPrecompileResult, Precompile, PrecompileHalt, PrecompileId, Precompiles, bn254,
        eth_precompile_fn, secp256r1,
    },
    primitives::{AddressSet, OnceLock, hardfork::SpecId},
};
use std::string::String;

/// Precompile provider for RISE — always uses the Jovian precompile set.
#[derive(Debug, Clone)]
pub struct OpPrecompiles {
    inner: EthPrecompiles,
}

impl Default for OpPrecompiles {
    fn default() -> Self {
        Self {
            inner: EthPrecompiles {
                precompiles: jovian(),
                spec: SpecId::default(),
            },
        }
    }
}

impl<CTX> PrecompileProvider<CTX> for OpPrecompiles
where
    CTX: ContextTr<Cfg: Cfg<Spec = SpecId>>,
{
    type Output = InterpreterResult;

    #[inline]
    fn set_spec(&mut self, _spec: SpecId) -> bool {
        false // RISE always uses Jovian precompiles
    }

    #[inline]
    fn run(
        &mut self,
        context: &mut CTX,
        inputs: &CallInputs,
    ) -> Result<Option<Self::Output>, String> {
        self.inner.run(context, inputs)
    }

    #[inline]
    fn warm_addresses(&self) -> &AddressSet {
        self.inner.warm_addresses()
    }

    #[inline]
    fn contains(&self, address: &revm::primitives::Address) -> bool {
        self.inner.contains(address)
    }
}

fn jovian() -> &'static Precompiles {
    static INSTANCE: OnceLock<Precompiles> = OnceLock::new();
    INSTANCE.get_or_init(|| {
        let mut precompiles = isthmus().clone();

        let mut to_remove = Precompiles::default();
        to_remove.extend([
            bn254::pair::ISTANBUL,
            bls12_381::ISTHMUS_G1_MSM,
            bls12_381::ISTHMUS_G2_MSM,
            bls12_381::ISTHMUS_PAIRING,
        ]);
        precompiles.difference(&to_remove);

        precompiles.extend([
            bn254_pair::JOVIAN,
            bls12_381::JOVIAN_G1_MSM,
            bls12_381::JOVIAN_G2_MSM,
            bls12_381::JOVIAN_PAIRING,
        ]);
        precompiles
    })
}

fn isthmus() -> &'static Precompiles {
    static INSTANCE: OnceLock<Precompiles> = OnceLock::new();
    INSTANCE.get_or_init(|| {
        let mut precompiles = granite().clone();
        precompiles.extend(precompile::bls12_381::precompiles());
        precompiles.extend([
            bls12_381::ISTHMUS_G1_MSM,
            bls12_381::ISTHMUS_G2_MSM,
            bls12_381::ISTHMUS_PAIRING,
        ]);
        precompiles
    })
}

fn granite() -> &'static Precompiles {
    static INSTANCE: OnceLock<Precompiles> = OnceLock::new();
    INSTANCE.get_or_init(|| {
        let mut precompiles = Precompiles::cancun().clone();
        precompiles.extend([secp256r1::P256VERIFY]);
        precompiles.extend([bn254_pair::GRANITE]);
        precompiles
    })
}

/// Bn254 pairing precompiles with OP-Stack input size limits.
mod bn254_pair {
    use super::*;

    const GRANITE_MAX: usize = 112_687;
    pub(super) const GRANITE: Precompile =
        Precompile::new(PrecompileId::Bn254Pairing, bn254::pair::ADDRESS, granite_fn);

    fn run_granite(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > GRANITE_MAX {
            return Err(PrecompileHalt::Bn254PairLength);
        }
        bn254::run_pair(
            input,
            bn254::pair::ISTANBUL_PAIR_PER_POINT,
            bn254::pair::ISTANBUL_PAIR_BASE,
            gas_limit,
        )
    }

    eth_precompile_fn!(granite_fn, run_granite);

    const JOVIAN_MAX: usize = 81_984;
    pub(super) const JOVIAN: Precompile =
        Precompile::new(PrecompileId::Bn254Pairing, bn254::pair::ADDRESS, jovian_fn);

    fn run_jovian(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > JOVIAN_MAX {
            return Err(PrecompileHalt::Bn254PairLength);
        }
        bn254::run_pair(
            input,
            bn254::pair::ISTANBUL_PAIR_PER_POINT,
            bn254::pair::ISTANBUL_PAIR_BASE,
            gas_limit,
        )
    }

    eth_precompile_fn!(jovian_fn, run_jovian);
}

/// BLS12-381 precompiles with OP Stack input size limits.
mod bls12_381 {
    use super::*;
    use revm::precompile::bls12_381_const::{G1_MSM_ADDRESS, G2_MSM_ADDRESS, PAIRING_ADDRESS};

    const ISTHMUS_G1_MSM_MAX: usize = 513_760;
    const JOVIAN_G1_MSM_MAX: usize = 288_960;
    const ISTHMUS_G2_MSM_MAX: usize = 488_448;
    const JOVIAN_G2_MSM_MAX: usize = 278_784;
    const ISTHMUS_PAIRING_MAX: usize = 235_008;
    const JOVIAN_PAIRING_MAX: usize = 156_672;

    pub(super) const ISTHMUS_G1_MSM: Precompile =
        Precompile::new(PrecompileId::Bls12G1Msm, G1_MSM_ADDRESS, isthmus_g1_msm_fn);
    pub(super) const ISTHMUS_G2_MSM: Precompile =
        Precompile::new(PrecompileId::Bls12G2Msm, G2_MSM_ADDRESS, isthmus_g2_msm_fn);
    pub(super) const ISTHMUS_PAIRING: Precompile = Precompile::new(
        PrecompileId::Bls12Pairing,
        PAIRING_ADDRESS,
        isthmus_pairing_fn,
    );
    pub(super) const JOVIAN_G1_MSM: Precompile =
        Precompile::new(PrecompileId::Bls12G1Msm, G1_MSM_ADDRESS, jovian_g1_msm_fn);
    pub(super) const JOVIAN_G2_MSM: Precompile =
        Precompile::new(PrecompileId::Bls12G2Msm, G2_MSM_ADDRESS, jovian_g2_msm_fn);
    pub(super) const JOVIAN_PAIRING: Precompile = Precompile::new(
        PrecompileId::Bls12Pairing,
        PAIRING_ADDRESS,
        jovian_pairing_fn,
    );

    eth_precompile_fn!(isthmus_g1_msm_fn, run_isthmus_g1_msm);
    eth_precompile_fn!(isthmus_g2_msm_fn, run_isthmus_g2_msm);
    eth_precompile_fn!(isthmus_pairing_fn, run_isthmus_pairing);
    eth_precompile_fn!(jovian_g1_msm_fn, run_jovian_g1_msm);
    eth_precompile_fn!(jovian_g2_msm_fn, run_jovian_g2_msm);
    eth_precompile_fn!(jovian_pairing_fn, run_jovian_pairing);

    fn run_isthmus_g1_msm(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > ISTHMUS_G1_MSM_MAX {
            return Err(PrecompileHalt::Other(
                "G1MSM input exceeds Isthmus limit".into(),
            ));
        }
        precompile::bls12_381::g1_msm::g1_msm(input, gas_limit)
    }

    fn run_jovian_g1_msm(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > JOVIAN_G1_MSM_MAX {
            return Err(PrecompileHalt::Other(
                "G1MSM input exceeds Jovian limit".into(),
            ));
        }
        precompile::bls12_381::g1_msm::g1_msm(input, gas_limit)
    }

    fn run_isthmus_g2_msm(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > ISTHMUS_G2_MSM_MAX {
            return Err(PrecompileHalt::Other(
                "G2MSM input exceeds Isthmus limit".into(),
            ));
        }
        precompile::bls12_381::g2_msm::g2_msm(input, gas_limit)
    }

    fn run_jovian_g2_msm(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > JOVIAN_G2_MSM_MAX {
            return Err(PrecompileHalt::Other(
                "G2MSM input exceeds Jovian limit".into(),
            ));
        }
        precompile::bls12_381::g2_msm::g2_msm(input, gas_limit)
    }

    fn run_isthmus_pairing(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > ISTHMUS_PAIRING_MAX {
            return Err(PrecompileHalt::Other(
                "Pairing input exceeds Isthmus limit".into(),
            ));
        }
        precompile::bls12_381::pairing::pairing(input, gas_limit)
    }

    fn run_jovian_pairing(input: &[u8], gas_limit: u64) -> EthPrecompileResult {
        if input.len() > JOVIAN_PAIRING_MAX {
            return Err(PrecompileHalt::Other(
                "Pairing input exceeds Jovian limit".into(),
            ));
        }
        precompile::bls12_381::pairing::pairing(input, gas_limit)
    }
}
