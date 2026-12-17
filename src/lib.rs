//! Client-side correlation of a request with a previously checked chain observation.
//! A match establishes input consistency only. It conveys no authority to act.
#![forbid(unsafe_code)]

/// Domain-specific identifiers are intentionally distinct, including in generated bindings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActorId(pub [u8; 32]);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Genesis(pub [u8; 32]);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockHash(pub [u8; 32]);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Registration {
    pub txid: [u8; 32],
    pub vout: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Network {
    NamecoinMain,
    NamecoinRegtest,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Subject {
    pub network: Network,
    pub genesis: Genesis,
    pub registration: Registration,
    pub actor: ActorId,
}

/// Both the height and the hash belong to the requested active-chain view.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    pub height: u64,
    pub hash: BlockHash,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Query {
    pub subject: Subject,
    pub evaluation: Position,
    pub horizon: Position,
}

/// SDK-local reasons. They do not extend the protocol refusal registry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mismatch {
    Height,
    Chain,
    Registration,
    Subject,
    Observation,
    Missing,
}

impl Query {
    fn validate(&self) -> Result<(), Mismatch> {
        if self.evaluation.height > self.horizon.height || self.horizon.height > (1u64 << 53) - 1 {
            return Err(Mismatch::Height);
        }
        if (self.evaluation.height == self.horizon.height)
            != (self.evaluation.hash == self.horizon.hash)
        {
            return Err(Mismatch::Observation);
        }
        Ok(())
    }

    /// Compare the locally pinned request to a proof provider's reported selection.
    /// Resolve chain membership, proof validity and freshness separately.
    pub fn correlate(&self, reported: Option<&Self>) -> Result<(), Mismatch> {
        self.validate()?;
        let other = reported.ok_or(Mismatch::Missing)?;
        other.validate()?;
        if self.subject.network != other.subject.network
            || self.subject.genesis != other.subject.genesis
        {
            return Err(Mismatch::Chain);
        }
        if self.subject.registration != other.subject.registration {
            return Err(Mismatch::Registration);
        }
        if self.subject.actor != other.subject.actor {
            return Err(Mismatch::Subject);
        }
        if self.evaluation != other.evaluation || self.horizon != other.horizon {
            return Err(Mismatch::Observation);
        }
        Ok(())
    }
}
