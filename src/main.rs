use arm::{
    Digest, evm::Resource, logic_proof::LogicProver, merkle_path::MerklePath, resource_logic::TrivialLogicWitness
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SimpleTransferWitness {}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TransferLogic {}

impl LogicProver for TransferLogic {
    type Witness = SimpleTransferWitness;
    fn proving_key() -> &'static [u8] {
        [].as_ref()
    }

    fn verifying_key() -> Digest {
        Digest::default()
    }

    fn witness(&self) -> &Self::Witness {
        &SimpleTransferWitness {}
    }
}


pub struct Parameters {
    /// the list of resources the transaction is expected to create.
    pub created_resources: Vec<Created>,
}

pub struct Created {
    /// The resource that is being created.
    pub resource: Resource,
    /// The witness data that is necessary to create this resource.
    pub witness_data: Box<dyn CreatedWitnessData>,
}

#[async_trait]
pub trait CreatedWitnessData {
    fn logic_witness(
        &self,
        resource: Resource,
        resource_path: MerklePath,
    ) -> Result<Box<dyn LogicProver<Witness = Self::Witness>>, String>;
}

pub struct ConsumedEphemeralWitnessData {}

impl CreatedWitnessData for ConsumedEphemeralWitnessData {
    fn logic_witness(
        &self,
        resource: Resource,
        resource_path: MerklePath,
    ) -> Result<Box<dyn CreatedWitnessData>, String> {
        Ok(Box::new(TrivialLogicWitness::default()))
    }
}


//----------------------------------------------------------------------------//
//                                Engine Traits                               //
//----------------------------------------------------------------------------//

fn main() {
    TrivialLogicWitness::default();
    TransferLogic{};
    // let witness_data =
    // let created = Created {
    //     resource: Resource::default(),
    //     witness_data:
    // }
}
